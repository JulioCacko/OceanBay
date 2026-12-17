# OceanBay 0.3.2 on Linux / Proton

Download OceanBay-0.3.2-linux-proton.zip from the
[v0.3.2 release](https://github.com/JulioCacko/OceanBay/releases/tag/v0.3.2).

This package contains the Windows launcher and engine with a Proton wrapper.
Linux launcher and gameplay validation remain outstanding. The stable GitHub
release label does not establish Proton compatibility.

## Requirements

Install umu-launcher, choose a Proton installation and create a dedicated Wine
prefix. The launcher uses WPF and .NET Framework 4.8, which must work inside
that prefix. The wrapper does not install these components.

## Launch

Extract the complete package. From the OceanBay directory, run:

~~~sh
PROTONPATH=/path/to/Proton WINEPREFIX=/path/to/oceanbay-prefix bash linux/run-launcher.sh
~~~

Keep linux/ beside OceanBay.exe. Set OCEANBAY_LAUNCHER to override the executable
path. The wrapper validates its inputs and invokes umu-run with the selected
Proton and prefix. It does not configure graphics or modify other prefixes.

Back up player data before testing. Report the distribution, Proton build, GPU,
driver and relevant logs with any failure. Review logs for private paths before
posting them to [Issues](https://github.com/JulioCacko/OceanBay/issues).

Package hashes and detached signatures accompany the release. Known performance
and GPU stability gaps are described in the [main README](../README.md).
