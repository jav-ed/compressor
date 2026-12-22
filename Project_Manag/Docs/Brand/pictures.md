# Pictures

The two pictures GitHub shows for this repository, both drawn from one page: `Code/Brand/brand_Picture.html`.

| File | Use |
|---|---|
| `social-preview.png` | The GitHub social preview (1280 by 640), what a shared link shows. Uploaded in the browser under Settings, General, Social preview (last on 2026-12-22). |
| `readme-opening-light.svg`, `readme-opening-dark.svg` | The opening of the README (1280 by 420). |

A repeat that points back to its first copy, which is what Brotli, gzip and Zstandard do. The numbers are real: the marked piece is 19 bytes long and starts 35 bytes after its first copy, counting the line break. Whoever changes the two lines counts again.

Draw them again after a change, with the helper of the `open-source` skill:

```bash
draw=.agents/skills/open-source/Code/draw_Image.py
out=Project_Manag/Docs/Brand
python3 $draw Code/Brand/brand_Picture.html $out/social-preview.png 1280x640
python3 $draw Code/Brand/brand_Picture.html $out/readme-opening-light.svg 1280x420 light
python3 $draw Code/Brand/brand_Picture.html $out/readme-opening-dark.svg 1280x420 dark
```

The fonts are read from `Compressor_Docs/public/fonts`. The top of the page holds the path to it. The skill's page on the social preview explains the upload.
