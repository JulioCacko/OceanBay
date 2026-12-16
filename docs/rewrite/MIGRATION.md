# Migrating OceanBay data

Keep the old installation until the new installation has been tested with your
saves. Do not run either game while importing.

In the new launcher's saves page, select **Import folder** and choose the old
OceanBay `data` directory. The importer recognizes the versioned save layout
and game storage. It reports replacements and creates a snapshot before
applying them. It does not modify the source folder.

Use **Import OceanBay settings** on the saves page and select the old title's
`settings.ini`. The launcher imports recognized choices, leaves unsupported
values out, and backs up its current graphics settings before changing them.
The old file is not changed. `menu_style.ini`, launcher preferences, shader
caches, and pipeline caches are not migrated.
