# App icons

Tauri needs platform icons referenced in `tauri.conf.json`
(`32x32.png`, `128x128.png`, `128x128@2x.png`, `icon.ico`).

Generate them from a single 1024x1024 source PNG with:

```bash
npm run tauri icon path/to/source-icon.png
```

This command writes all required icon sizes into this folder.
