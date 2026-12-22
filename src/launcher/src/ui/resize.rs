//! The menus drawn larger on a screen bigger than their layout: on the Brick's 1024x768
//! panel they are laid out at 640x480 and scaled by 1.6, the way games are
//! (`libretro/scale.rs`): each screen pixel inside one menu pixel shows it, and one across
//! a boundary blends the two by how much of each it covers. Every menu pixel then keeps
//! the same apparent size, which nearest-neighbour scaling would make one or two screen
//! pixels wide, and the edges soften by less than a screen pixel.

use crate::libretro::scale::{axis_weights, mix};
use crate::ui::canvas::Canvas;
use crate::ui::color::Rgb;
use crate::ui::fb::Area;

fn xrgb(color: Rgb) -> u32 {
    u32::from(color.0) << 16 | u32::from(color.1) << 8 | u32::from(color.2)
}

/// From the menus' size to the screen's.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Resize {
    pub from: (usize, usize),
    pub to: (usize, usize),
}

impl Resize {
    /// A point of the menus on the screen.
    pub fn point(&self, (x, y): (usize, usize)) -> (usize, usize) {
        (x * self.to.0 / self.from.0, y * self.to.1 / self.from.1)
    }

    /// The screen pixels an area of the menus covers, even in part.
    pub fn area(&self, (x, y, w, h): Area) -> Area {
        let (left, top) = self.point((x, y));
        let right = ((x + w) * self.to.0).div_ceil(self.from.0).min(self.to.0);
        let bottom = ((y + h) * self.to.1).div_ceil(self.from.1).min(self.to.1);
        (left, top, right.saturating_sub(left), bottom.saturating_sub(top))
    }

    /// The size a canvas of the menus, such as a sign, takes on the screen.
    pub fn size(&self, (width, height): (usize, usize)) -> (usize, usize) {
        ((width * self.to.0).div_ceil(self.from.0), (height * self.to.1).div_ceil(self.from.1))
    }
}

/// Screen lines at which the scaling is shared with a second core.
const BAND_MIN_LINES: usize = 64;

/// `canvas` scaled to `size`, as XRGB8888 pixels, keeping only the part in `rect`, which is
/// in the scaled size. A large part is scaled in two bands at once, on two cores.
pub fn scaled_rect(canvas: &Canvas, size: (usize, usize), (x, y, w, h): Area) -> Vec<u32> {
    if canvas.width == 0 || canvas.height == 0 {
        return Vec::new();
    }
    let columns = axis_weights(canvas.width, size.0);
    let rows = axis_weights(canvas.height, size.1);
    let (x_end, y_end) = ((x + w).min(size.0), (y + h).min(size.1));
    let columns = &columns[x.min(x_end)..x_end];
    let rows = &rows[y.min(y_end)..y_end];
    let mut out = vec![0; columns.len() * rows.len()];
    if rows.len() < 2 * BAND_MIN_LINES || columns.is_empty() {
        scale_band(canvas, columns, rows, &mut out);
        return out;
    }
    let split = rows.len() / 2;
    let (top, bottom) = out.split_at_mut(split * columns.len());
    std::thread::scope(|scope| {
        scope.spawn(|| scale_band(canvas, columns, &rows[split..], bottom));
        scale_band(canvas, columns, &rows[..split], top);
    });
    out
}

/// Scales the screen lines `rows` into `out`, each canvas row across only once, as the
/// lines that show it, alone or blended with the next, follow each other.
fn scale_band(canvas: &Canvas, columns: &[(usize, u32)], rows: &[(usize, u32)], out: &mut [u32]) {
    let width = columns.len();
    // Two scaled canvas rows, `first` and the one after it, as the lines need them
    let (mut upper, mut lower) = (vec![0; width], vec![0; width]);
    let (mut upper_row, mut lower_row) = (usize::MAX, usize::MAX);
    for (line, &(first, weight)) in out.chunks_exact_mut(width).zip(rows) {
        if upper_row != first {
            if lower_row == first {
                std::mem::swap(&mut upper, &mut lower);
                lower_row = usize::MAX;
            } else {
                scale_line(canvas, first, columns, &mut upper);
            }
            upper_row = first;
        }
        if weight == 256 {
            line.copy_from_slice(&upper);
            continue;
        }
        if lower_row != first + 1 {
            scale_line(canvas, first + 1, columns, &mut lower);
            lower_row = first + 1;
        }
        for ((pixel, &a), &b) in line.iter_mut().zip(&upper).zip(&lower) {
            *pixel = mix(a, b, weight);
        }
    }
}

/// One canvas row scaled across, at the given columns.
fn scale_line(canvas: &Canvas, row: usize, columns: &[(usize, u32)], out: &mut [u32]) {
    let source = &canvas.pixels[row * canvas.width..(row + 1) * canvas.width];
    for (pixel, &(first, weight)) in out.iter_mut().zip(columns) {
        let a = xrgb(source[first]);
        *pixel = if weight == 256 { a } else { mix(a, xrgb(source[first + 1]), weight) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::canvas::Theme;

    fn canvas(width: usize, height: usize, pixels: &[Rgb]) -> Canvas {
        let mut canvas = Canvas::new(width, height, Theme::default());
        canvas.pixels = pixels.to_vec();
        canvas
    }

    #[test]
    fn whole_scales_repeat_each_pixel() {
        let source = canvas(2, 1, &[Rgb(1, 0, 0), Rgb(0, 0, 2)]);
        assert_eq!(scaled_rect(&source, (2, 1), (0, 0, 2, 1)), [0x01_0000, 0x02]);
        assert_eq!(scaled_rect(&source, (4, 2), (0, 0, 4, 2)), [0x01_0000, 0x01_0000, 0x02, 0x02, 0x01_0000, 0x01_0000, 0x02, 0x02]);
    }

    #[test]
    fn at_1_6_a_screen_pixel_across_a_boundary_blends_the_two() {
        let source = canvas(5, 1, &[Rgb(0, 0, 0), Rgb(255, 255, 255), Rgb(0, 0, 0), Rgb(255, 255, 255), Rgb(0, 0, 0)]);
        let scaled = scaled_rect(&source, (8, 1), (0, 0, 8, 1));
        assert_eq!(scaled.len(), 8);
        // Black, then a blend, as the second screen pixel covers part of the white one
        assert_eq!(scaled[0], 0);
        assert!(scaled[1] > 0 && scaled[1] < 0xFF_FFFF, "{:06x}", scaled[1]);
    }

    #[test]
    fn a_part_is_the_same_as_that_part_of_the_whole() {
        let pixels: Vec<Rgb> = (0..48).map(|n| Rgb(n * 5, 255 - n * 5, n)).collect();
        let source = canvas(8, 6, &pixels);
        let whole = scaled_rect(&source, (13, 10), (0, 0, 13, 10));
        let part = scaled_rect(&source, (13, 10), (3, 2, 5, 4));
        let expected: Vec<u32> = (2..6).flat_map(|y| whole[y * 13 + 3..y * 13 + 8].to_vec()).collect();
        assert_eq!(part, expected);
    }

    /// Each line on its own, without keeping scaled rows from one line to the next.
    fn line_by_line(canvas: &Canvas, size: (usize, usize)) -> Vec<u32> {
        let columns = axis_weights(canvas.width, size.0);
        let mut out = Vec::new();
        let (mut upper, mut lower) = (vec![0; size.0], vec![0; size.0]);
        for (first, weight) in axis_weights(canvas.height, size.1) {
            scale_line(canvas, first, &columns, &mut upper);
            if weight == 256 {
                out.extend_from_slice(&upper);
            } else {
                scale_line(canvas, first + 1, &columns, &mut lower);
                out.extend(upper.iter().zip(&lower).map(|(&a, &b)| mix(a, b, weight)));
            }
        }
        out
    }

    #[test]
    fn keeping_scaled_rows_changes_nothing() {
        let pixels: Vec<Rgb> = (0..64 * 48).map(|n| Rgb((n * 37 % 256) as u8, (n * 11 % 256) as u8, (n % 5 * 50) as u8)).collect();
        let source = canvas(64, 48, &pixels);
        for size in [(102, 77), (128, 96), (64, 48), (100, 300)] {
            assert_eq!(scaled_rect(&source, size, (0, 0, size.0, size.1)), line_by_line(&source, size), "{size:?}");
        }
    }

    #[test]
    fn two_bands_give_the_same_picture_as_one() {
        let pixels: Vec<Rgb> = (0..640 * 480).map(|n| Rgb((n % 251) as u8, (n / 640 % 253) as u8, (n % 7 * 30) as u8)).collect();
        let source = canvas(640, 480, &pixels);
        let whole = scaled_rect(&source, (1024, 768), (0, 0, 1024, 768));
        let columns = axis_weights(640, 1024);
        let rows = axis_weights(480, 768);
        let mut single = vec![0; 1024 * 768];
        scale_band(&source, &columns, &rows, &mut single);
        assert_eq!(whole, single);
    }

    #[test]
    fn the_brick_draws_its_menus_at_640x480_on_its_1024x768_panel() {
        let resize = Resize { from: (640, 480), to: (1024, 768) };
        assert_eq!(resize.point((640, 480)), (1024, 768));
        assert_eq!(resize.point((5, 5)), (8, 8));
        // An area always covers every screen pixel it touches: menu pixel 1 is 1.6 to 3.2
        assert_eq!(resize.area((1, 1, 1, 1)), (1, 1, 3, 3));
        assert_eq!(resize.area((0, 0, 640, 480)), (0, 0, 1024, 768));
        assert_eq!(resize.size((240, 20)), (384, 32));
    }
}
