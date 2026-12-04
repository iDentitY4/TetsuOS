# The boot script of a root slot, run by U-Boot's RAUC bootmeth (uboot.fragment), which
# chose the slot, counted the try, and set devtype, devnum and distro_rootpart. The kernel
# arguments stay in the slot's own extlinux.conf, as on the H700 (board/h700/boot.cmd).
# The A133 image has one device so far, so there is no device.txt to read.
setenv fdtfile allwinner/sun50i-a133-trimui-brick.dtb
# Bring-up: the boot script ran (uboot.fragment, patches/uboot/0005). The | is quoted: a
# bare one is a syntax error to U-Boot's hush, which then runs none of the script.
setexpr.l tetsu_try *0x0700011c "|" 0x20
mw.l 0x0700011c ${tetsu_try}
sysboot ${devtype} ${devnum}:${distro_rootpart} any ${scriptaddr} /boot/extlinux/extlinux.conf
# Bring-up: sysboot returned, so it couldn't load or start the kernel
setexpr.l tetsu_try *0x0700011c "|" 0x40
mw.l 0x0700011c ${tetsu_try}
