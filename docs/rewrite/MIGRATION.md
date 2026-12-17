# Migrating OceanBay data

Keep the old installation until the new installation has been tested with your
saves. Do not run either game while importing.

On first use with an empty data folder, the Windows launcher looks for
compatible saves under local application data and near the installation
and game directories. It recognizes the title's save layout even when a
folder has been renamed. One compatible profile imports automatically.
Choose between multiple profiles by folder and latest save date.

For other locations, use **Import folder** on the saves page and choose
one profile's `data` directory. The importer recognizes the versioned save
layout and game storage. It reports replacements and creates a snapshot
before applying them. It does not modify the source folder.

The selected profile's `achievements.txt` stores ID, percentage and unlock
time. A malformed entry pauses the import. Choose **Import saves without
achievements** or **Cancel**. Cancellation leaves the original files intact.

The portable ZIP uses sibling `App` and `PlayerData` folders. Start
`App/OceanBay.exe` and move the entire OceanBay folder when relocating.
Keep the marker file `App/OceanBay.portable` beside the launcher.

Automatic migration checks the selected title's `settings.ini` for compatible
options. To import those options separately, use **Import OceanBay settings**
on the saves page and select the old title's
`settings.ini`. The launcher imports recognized choices, leaves unsupported
values out, and backs up its current graphics settings before changing them.
The old file is not changed. `menu_style.ini`, launcher preferences, shader
caches, and pipeline caches are not migrated.
