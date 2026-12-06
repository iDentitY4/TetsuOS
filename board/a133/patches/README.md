# A133 patches

The A133 board, so far the TrimUI Brick only (issue #48), is a bring-up: these patches
are what it needs to start from the microSD card and be reached over USB. The values
in them come from the vendor's device tree of a running Brick (its `/dram` node,
`power_sply` and the PMIC, SD and USB nodes), which a tester sent.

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
  (the same as the Linux one) to `dts/upstream`.
- `uboot/0004-power-axp-set-only-a-DCDC-s-voltage-field-in-the-SPL.patch` makes the SPL
  change only a DCDC's voltage bits. It wrote the whole register, which cleared bit 7 of
  the Brick's DCDC2 (0xa8 under the vendor's system, 900 mV).
- `uboot/0005-sunxi-A133-try-several-LPDDR3-settings-at-boot.patch`, for the bring-up:
  with `SUNXI_DRAM_A133_LPDDR3_TRIES` the SPL tries six LPDDR3 settings from the vendor's
  device tree in turn, until one trains and passes a memory test. The first test image
  (`brick-test.1`, with boot0's settings only) showed no sign of life. Each try is
  recorded in the RTC's general purpose register 7 (0x0700011c), which keeps its value
  through a power-off: 0x5454TTSS, with TT the try and SS 01 started, 02 trained and 03
  used. U-Boot's boot command and the boot script add 0x10 and 0x20 to SS, the boot
  script 0x40 if `sysboot` returns (no kernel started), and the first init script
  (`board/a133/bringup/S00bringup`) 0x80. That one needs `clk_ignore_unused` in
  `extlinux.conf`: Linux otherwise turns off the RTC's bus clock before init, and the
  write is lost. It also keeps rewriting `bringup-log.txt` on TETSU-BOOT for 3 minutes. Once one setting is
  known to work, it goes into the defconfig and this comes out.
- `uboot/0006-sunxi-record-the-boot-s-stages-in-an-RTC-register.patch`, for the bring-up:
  with `SUNXI_BRINGUP_RTC_MARKS`, the SPL's jump to BL31 and U-Boot proper's board
  hooks write their stage to the low byte of the same register, which brick-test.3 left
  at 03 (RAM up) while the Brick hung: 04 SPL jumping to BL31, 07 U-Boot proper started,
  08 `board_init`, 09 `misc_init_r`, 0a `board_late_init`, 0b after `initr_net`, 0c the
  main loop.

## Linux

- `linux/0001-arm64-dts-allwinner-add-the-TrimUI-Brick.patch` adds the Brick's device
  tree: the microSD slot, the AXP717 with its rails as the vendor's boot0 sets them (its
  device tree's `power_sply` node: ALDO3, for one, is 3.3V there and 1.8V from the PMIC),
  and the USB-C port as a USB device. It has no CPU operating points, as the CPU's regulator (a TCS4838) has no
  driver, and the eMMC stays disabled: `/usr/sbin/cards` would take it for the H700's
  second card slot.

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

## TF-A

- `arm-trusted-firmware/0001-fix-allwinner-restart-the-watchdog-count-on-system-reset.patch`
  restarts the watchdog's count on a reset, which otherwise fails if the watchdog was
  already running with a longer timeout. The Smart Pro port found and fixed the same.
- `arm-trusted-firmware/0002-feat-allwinner-record-BL31-s-stages-in-an-RTC-register.patch`,
  for the bring-up: BL31 writes 05 at the end of its early setup and 06 when its platform
  setup is done, between U-Boot's stages (`uboot/0006`).
