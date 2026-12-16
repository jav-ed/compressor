# Setup: Internal Repo Paths

This file records first-party repo shortcut names and host-scoped full checkout paths. Use shortcut names in docs first, then resolve them here only when an absolute path matters.

Full paths can differ between hosts and clones. Before relying on a full path, verify which host you are on with the `remote-helper` skill: javPc is the development machine, g12 the production server.

External or third-party reference clones do not belong here. Track those in `repos_List.md`.

## javPc

| Shortcut | Full path on `javPc` | Use |
|---|---|---|
| `Compressor_Project` | `~/Schreibtisch/Javed/0_Right_Sirat/1_Code/01_Projects/07_Infrastruc/02_Web_Tools/02_Workfl_Comp/Compressor` | Plain project folder that holds the code and the docs repository side by side. |
| `Compressor` (this repo) | `<Compressor_Project>/Compressor_Cli_Code` | Where the tool is developed and release builds are made (Forgejo `web-service-dev/rust_Compressor`, public on GitHub as `jav-ed/compressor` once published). |
| `Compressor_Docs` | `<Compressor_Project>/Compressor_Docs` | The documentation site for `compressor.javedab.com`. |
| `Compressor_Bin` | `~/.local/bin/compressor` | Symlink to this repo's `target/release/compressor`, so every release build is live at once. |
| `CI_CD` | `~/Schreibtisch/Javed/0_Right_Sirat/1_Code/01_Projects/07_Infrastruc/02_Web_Tools/02_Workfl_Comp/CI_CD` | The Woodpecker and Forgejo runtime whose site pipelines call the compress step. |
| `Og_Image` | `~/Schreibtisch/Javed/0_Right_Sirat/1_Code/01_Projects/07_Infrastruc/02_Web_Tools/02_Workfl_Comp/Og_Image` | Sibling web tool: social cards, made before the compress step. |
| `Index_Now` | `~/Schreibtisch/Javed/0_Right_Sirat/1_Code/01_Projects/07_Infrastruc/02_Web_Tools/02_Workfl_Comp/Index_Now` | Sibling web tool: IndexNow notifications after a deploy. |
| `Web_Compression_Study` | `~/Schreibtisch/Javed/0_Right_Sirat/1_Code/04_Research/01_Public/02_Web_Compression_Study` | The public study that measures this tool on a real site. |
| `Quran_Code` | `~/Schreibtisch/Javed/0_Right_Sirat/1_Code/01_Projects/03_Apps/02_Quran/01_Quran_Code` | The app that packs native and data files with `--include-extension` and `--report`. |

Every site pipeline names `Compressor_Bin` as `CI_COMPRESSOR_BIN` in its `env.env` (find them with `rg CI_COMPRESSOR_BIN`), so a move of this repo needs only the link changed. Until the site repositories commit that change, a temporary link `<Compressor_Project>/target` points at this repo's `target`, so their committed configs still find the binary ([open issues](../../Live_Working/open_Issues.md)).

## g12

| Shortcut | Full path on `g12` | Use |
|---|---|---|
| `Compressor` | `~/Desk/Code/01_Infrastruc/02_Web_Tools/02_Workfl_Comp/Compressor` | A clone of this repository to read. Do not build here: g12 has too little memory to compile it. |
| `Compressor_Bin` on g12 | `/usr/local/bin/compressor` | The binary the `Web_Compression_Study` runs on g12. Built on javPc and installed with `just g12-install`, only when the user asks ([The binary on g12](g12_Binary.md)). |

The g12 rows were checked on the host on 2026-12-16. No site pipeline uses the g12 binary: they all run on javPc.
