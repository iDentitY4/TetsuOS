# A133 patches

The A133 board, so far the TrimUI Brick only (issue #48). These patches start it from
the microSD card, reach it over USB, and drive its panel, controls, vibration motor,
sound and battery.
The values in them come from the vendor's device tree of a running Brick (its `/dram`
node, `power_sply` and the PMIC, SD, USB and LCD nodes), which a tester sent, unless a
patch says otherwise. Much of the A133 support is the TrimUI Smart Pro port's
(github.com/leow149/trimui-a133-mainline-port), the same SoC; the Brick's controls and
panel init sequence come from github.com/jkingston/trimui-brick-kernel.

## U-Boot

- `uboot/0001-sunxi-A133-add-LPDDR3-timings.patch` adds the LPDDR3 timings the A133
  driver was missing. They are the H616's (`h616_lpddr3.c`): the controller is the same,
  and the Brick's boot0 sets LPDDR3 up as the H616's does (MR1 0x83, MR2 0x1c). It also
  makes the driver write those mode registers, as its PHY setup already expects them.
- `uboot/0002-sunxi-A133-load-BL31-at-the-start-of-DRAM.patch` loads BL31 at
  0x40000000, where TF-A's A133 port runs it. The TrimUI Smart Pro port
  (github.com/leow149/trimui-a133-mainline-port) has the same change.
- `uboot/0003-sunxi-add-the-TrimUI-Brick.patch` adds `trimui_brick_defconfig`, with the
  RAM settings, the CPU at 816 MHz and the RAM rail at 1.2V, and the Brick's device tree
  (the Linux one without the display and controls) to `dts/upstream`.
- `uboot/0004-power-axp-set-only-a-DCDC-s-voltage-field-in-the-SPL.patch` makes the SPL
  change only a DCDC's voltage bits. It wrote the whole register, which cleared bit 7 of
  the Brick's DCDC2 (0xa8 under the vendor's system, 900 mV).
- The bring-up's diagnostics are gone since brick-test.11: the SPL tried six LPDDR3
  settings and every stage up to userspace marked the RTC's general purpose register 7
  (0x0700011c), which the vendor's system could read after a failed start. The first
  setting, boot0's, worked, and is the defconfig's. The git history has them.

## Linux

- `linux/0001-arm64-dts-allwinner-add-the-TrimUI-Brick.patch` adds the Brick's device
  tree: the microSD slot, the AXP717 with its rails as the vendor's boot0 sets them (its
  device tree's `power_sply` node: ALDO3, for one, is 3.3V there and 1.8V from the PMIC),
  and the USB-C port as a USB device. It has no CPU operating points (0036 adds them),
  and the eMMC stays disabled: `/usr/sbin/cards`
  would take it for the H700's second card slot.
- `linux/0002` to `0006` make the USB PHY work on the A133. They are the TrimUI Smart
  Pro port's (github.com/leow149/trimui-a133-mainline-port, its patches 0002, 0039, 0040,
  0041 and 0067), unchanged; they apply to 7.2.15 with offsets only. Mainline drives the
  A100's PHY as the D1's, which leaves out what the A133 needs: PHY1 as the "SIDDQ
  helper" (its clock, reset and SIDDQ, as PHY2 on the H616), the analog tuning, and a
  pulse on PHY register 0x3c (the vendor's UsbPhyEndReset). Without them the Brick's
  gadget was bound but never seen by the PC (brick-test.8 and .9: `not attached`, with
  PHYCTL 0x22 where the vendor's system has 0x20). 0006 gives the PHY the EHCI bus
  clocks, which its PMU registers need, and 0002 fixes the helper path turning off the
  wrong PHY's clock.
- `linux/0007` to `0024` are the Smart Pro port's A133 display pipeline: the display
  engine's mixer, the TCON top and TCON, the DSI host's long reads, the PWM controller
  (backlight), the IOMMU the mixer goes through, SRAM C for the display engine and the
  clocks (its patches 0007, 0014, 0015, 0018 to 0025, 0031, 0058 to 0060, 0070, 0072 and
  0073). They apply to 7.2.15 with offsets only, but for 0024 (its 0073), rebased onto
  7.2.15's `sun50i-a100.dtsi` with its nodes unchanged. Its 0026, the panel's rotation
  for the Smart Pro's portrait panel, isn't needed and didn't apply.
- `linux/0025-drm-panel-add-the-TrimUI-Brick-s-JD9168-panel.patch` drives the Brick's
  1024x768 panel. The vendor's device tree names its driver otm1289a, as on the Smart
  Pro, but it is a Jadard JD9168: the init sequence and power-up timing are those of
  jkingston's kernel, which took them from the vendor's driver.
- `linux/0026-arm64-dts-allwinner-brick-add-the-display-and-controls.patch` adds the
  panel on DSI0 (PD0..PD9 switched to DSI), its PWM backlight on PD23 with PH18, the
  buttons and volume keys as GPIO keys, with the H700 handhelds' codes, and the
  vibration motor on PH3. The controls' pins are those jkingston's kernel found.
- `linux/0027-mfd-axp20x-power-off-the-AXP717-with-its-own-register.patch`: the kernel's
  power-off wrote the older AXPs' register 0x32, which the AXP717 doesn't have, and left
  it to TF-A, which turns the H700 off but not the Brick (brick-test.11: the screen went
  off, but only a 10 s press turned it off). It now sets bit 0 of 0x27, as TF-A does.
- `linux/0028` to `0032` are the Smart Pro port's A133 audio codec: its clocks, binding,
  driver with the headphone amplifier, headphone jack detection and node (its patches
  0016 and 0032 to 0034, and 0065). 0031 and 0032 are rebased onto 7.2.15 (the codec's
  probe returns on its own line there, and the dtsi has no LRADC node), their code and
  node unchanged.
- `linux/0033-arm64-dts-allwinner-brick-add-the-sound-and-the-battery.patch`: the speaker
  and headphones share the codec's headphone output, with the speaker's amplifier on PH6
  (the vendor's `gpio-spk`), as on the Smart Pro. The battery is the vendor device
  tree's: 3000 mAh, charged at 1 A to 4.2V. The USB input limit is the H700's 1.5 A.
- `linux/0034-ASoC-sun4i-codec-allow-the-A100-jack-detection-to-be-inverted.patch` and
  `linux/0035-arm64-dts-allwinner-brick-invert-the-jack-detection.patch`: the Brick's
  jack raises the codec's removal event when headphones go in and its plug-in event when
  they come out, the other way round from the Smart Pro (brick-test.13: the speaker was
  muted at start with nothing plugged in, stayed on with headphones in and went off when
  they came out). 0034 adds `allwinner,jack-detect-inverted`, which swaps the two, and
  0035 sets it on the Brick.
- `linux/0036-arm64-dts-allwinner-brick-add-the-CPU-s-speeds.patch`: the CPU's supply,
  a TCS4838 at 0x41, reads ID 0x88, which mainline's fan53555 driver takes as a Silergy
  SYR82x with the same registers; VSEL0 is in use, as under the vendor's system. The
  vendor's table has eleven speed bins with their own voltages. A chip whose speed fuse
  reads 0x8000, bin c0 like the tester's, gets c0's voltages up to 1800 MHz (the vendor's
  1992 MHz at 1250 mV is left out); any other fuse gets the speeds every bin has, 408 to
  1200 MHz, each at the highest voltage any bin gets. The regulator is held to 900 to
  1187.5 mV.
- `linux/0037` to `0040` are the H700 board's patches 0010 (the power button's press
  that wakes the device isn't reported), 0011 (the codec's suspend), 0012 (the USB
  session kept through sleep) and 0016 (an effect updated while playing stops), which
  are about drivers rather than boards and apply unchanged.
- `linux/0041-arm64-dts-allwinner-a100-Add-CPU-thermal-trips.patch` is the Smart Pro
  port's 0063: the CPU slows down from 80 C and the device powers off at 110 C, the
  vendor's values. Rebased onto 7.2.15's includes, its trips and maps unchanged.
- `linux/0042-cpufreq-sun50i-add-the-A133-s-speed-fuse.patch` reads the A133's speed
  fuse, the SID's first two bytes, for 0036's table: 0x8000 is index 1, anything else 0.

## TF-A

- `arm-trusted-firmware/0001-fix-allwinner-restart-the-watchdog-count-on-system-reset.patch`
  restarts the watchdog's count on a reset, which otherwise fails if the watchdog was
  already running with a longer timeout. The Smart Pro port found and fixed the same.
