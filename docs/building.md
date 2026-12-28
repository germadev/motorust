# Building and releasing

How to build and run motorust on the desktop and in the browser, and how the GitHub Actions workflows test, package and publish it. For the code layout see [architecture.md](architecture.md); for how to play see [gameplay.md](gameplay.md).

## Requirements

- **Rust 1.95 or later** (install it with [rustup](https://rustup.rs)). The crate uses edition 2024 and declares `rust-version = "1.95"`.
- **`make`**, for the shortcuts below. They are thin wrappers around `cargo`, so without `make` (for example on Windows) you can run the `cargo` commands directly.
- **Linux only:** the system libraries Bevy needs (a C++ compiler, `pkg-config`, ALSA, udev, X11 and Wayland). `make install` installs them with `apt`, `dnf` or `pacman`, using `sudo` unless you are root. On other distributions, install the packages listed in [Bevy's Linux dependencies](https://github.com/bevyengine/bevy/blob/main/docs/linux_dependencies.md).
- **macOS:** nothing else; `make install` only downloads the crates.

## The engine

The engine is a crate of its own, `motorust_engine`, in its public repository, [jgermade/motorust-engine](https://github.com/jgermade/motorust-engine). The game depends on it by that repository and a tag (`Cargo.toml`, in `[dependencies]` and `[dev-dependencies]`, the latter with its `testing` feature): Cargo fetches its sources at that tag and builds them with the game. Its releases' builds (its demo, the engine on its own content) are not used here.

- **A new version of the engine**: released in its repository (its `release.yml`, which tags it `vX.Y.Z`), then the tag changed in both places in `Cargo.toml`, and `cargo update -p motorust-engine`.
- **Working on both at once**: the engine's clone beside this one (`../motorust-engine`), and a `[patch]` pointing at it, in `.cargo/config.toml` (ignored by git, never committed):

  ```toml
  [patch."https://github.com/jgermade/motorust-engine"]
  motorust-engine = { path = "../motorust-engine" }
  ```

  The game then builds with the clone as it is (and `Cargo.lock` names the clone instead of the tag: that change is not committed either); the engine's changes are committed, tested and released in its repository.
- **Another version of the engine for a while** (a branch, a tag or a commit of its repository, or a clone of it): `ENGINE` with `make up`, `build`, `app`, `test` and `bench`, as `make up ENGINE=my-branch`, `make test ENGINE=v0.0.20` or `make up ENGINE=../motorust-engine`; `make up ENGINE=same` takes the engine's branch named as the game's current one, for a change made on both at once on branches of the same name (it stops if the game is on no branch, or the engine has no branch of that name). `tools/with_engine.sh` checks a branch, tag or commit out in `.tmp/engine/<name>` (cloned the first time, fetched again each time, a branch at its latest), runs cargo with a `[patch]` pointing there given with `--config` (nothing written to `.cargo/config.toml`), and puts `Cargo.lock` back as it was afterwards. Nothing to commit.
- **What else of the engine the game uses**: its credits, which the packages carry as `CREDITS-ENGINE.md`, and its tools (`tools/circuit_layout.py`), found where Cargo has its sources by `tools/engine_dir.sh`.

## Make targets

```sh
make install   # system dependencies (Linux: apt, dnf or pacman) and crates
make up        # runs the game in development mode
make build     # optimised build in target/release/motorust
make app       # (macOS) the optimised build as target/release/Motorust.app
make test      # runs the tests
make bench     # rides every track alone under each graphics setting; results in bench-results/
make bench.push  # commits bench-results/ and pushes it to the branch
```

| Target | Runs | What it does |
|---|---|---|
| `make` / `make help` | | Lists the targets. |
| `make install` | Linux packages, then `cargo fetch` | Installs the system dependencies (Linux only) and downloads the crates. Fails early if `cargo` is missing. |
| `make up` | `cargo run --features dynamic` | Builds and starts the game with the `dev` profile, Bevy linked dynamically (see below). With `ENGINE=...`, on another version of the engine (see "The engine"); in this build the tracks menu opens the map editor with E. |
| `make build` | `cargo build --release` | Optimised executable in `target/release/motorust` (`motorust.exe` on Windows). |
| `make app` | `cargo build --release`, then `tools/make-app.sh` | macOS only: `target/release/Motorust.app` around the optimised executable (with the icon and `assets/Info.plist`), to open from Finder or keep in the Dock. Its Info.plist says it is a racing game (`LSApplicationCategoryType` `public.app-category.racing-games`, `LSSupportsGameMode`), so macOS (Sonoma and later) turns its Game Mode on when the game goes fullscreen, which a bare executable run from the terminal never gets. The CI's `.app` is made by the same script. Launched from Finder, the game runs from `/`: the benchmark is for `make bench`. |
| `make test` | `cargo test` | Runs the tests (see [architecture.md](architecture.md#tests)). |
| `make bench` | `cargo run --release -- --bench` (on macOS under `caffeinate -dis`, so the display does not sleep and take the game's window with it) | The benchmark: the game rides every track on its own, in free ride on autopilot, with one player and with two, under each graphics setting worth comparing (shadows high, medium and low; the ground out of the shadows; MSAA 4× and 2× (where the GPU has two samples), SMAA, FXAA or none; lighter far trees; the world drawn at 70 % and 50 % of the window's resolution; the relief off, at speed, with parallax and on the road; the lawn's tiling; less detail for two players, and that at 70 %, without relief and with the ground out of the shadows), with the frame rate unlimited. Each track is ridden all round, once with one player and once with two, the settings taking turns of 2 s (after half a second to settle) all over the lap, each round in another order, so that every setting is measured on the same roads as the rest; it rides on until it has gone all round and each one has been measured for 10 s (`MOTORUST_BENCH_SECONDS`); each lap begins with every setting tried once, unmeasured, while the shaders compile. On the tracks in `MOTORUST_BENCH_TRACKS` (as `0,2`) or all of them. It says what it is doing in the terminal (the machine: system, CPU, memory, GPU, window, the game's version and commit; where the results go; each lap as it starts, every quarter of it, and as it ends each setting's frame rate, slowest 1 %, frame times, simulation time and CPU, and where on the lap it was slowest and fastest) and on the screen, under the frame rate (the lap, the setting on, the pixels the world is drawn at, how far round). The results go to `bench-results/` in the folder it is run from (the repository, with `make bench`), one file for each run named after when (UTC), the system, the CPU and the GPU (`2026-10-16_1830_macos-26-3-1_apple-m1-pro.txt`), headed with the machine and the commit, each lap's lines written as soon as it is measured, with the run's performance log beside it (`.perf.log`): runs on several machines sit side by side, to commit and compare. Esc stops it, keeping the laps it has measured (not the one under way), and prints the table so far (closing the window or Ctrl+C keep it too). The player's settings are used as they are and never saved over. |
| `make bench.push` | `git add bench-results`, `git commit -- bench-results`, `git pull --rebase --autostash`, `git push` | Commits the benchmark's results (only `bench-results/`, whatever else is changed and not committed) as "bench: results from <machine>", brings in first what other machines have pushed to the branch (anything not committed is put aside and back), and pushes. With nothing new it says so and makes no commit. |

### Build times and profiles

The first build takes several minutes because it compiles all of Bevy; later builds are quick. `make up` runs smoothly even though it is a development build, because `Cargo.toml` tunes the profiles:

| Profile | Settings | Why |
|---|---|---|
| `dev` | `opt-level = 1` for motorust, `opt-level = 3` for every dependency | Our code compiles fast, while Bevy stays fast at runtime (unoptimised Bevy runs at a few FPS). |
| `release` | `codegen-units = 1`, `lto = "thin"` | Maximum performance in exchange for slower builds. |

`make up` links Bevy dynamically (the game's `dynamic` feature, Bevy's `dynamic_linking`): Bevy is one shared library (`libbevy_dylib`), built once, and after a change to the game only the game is compiled and linked again: about 2 s, where linking the whole of Bevy into it takes 7 to 11 s (measured on Linux). The first `make up` builds Bevy that way (about a quarter of an hour), beside the ordinary build `cargo test` and `make build` use; both are kept in `target/`, so going from one to the other recompiles only the game. It is for development only: the executable needs that library beside it, and a release build with the feature does not compile (`src/main.rs`). The linker is already a fast one where it matters: Rust links with LLD on Linux x86_64 (since 1.90), and macOS's own linker is fast.

## Starting part way round the lap

To look at the scenery of a stretch without riding all the way to it, start
the game with the distance you want, in metres along the lap:

```sh
cargo run -- --from 3700        # or MOTORUST_FROM=3700 make up
```

The whole grid stands there instead of behind the finish line, in whatever
track and mode are chosen (the distance wraps round, so 3700 on a 1.6 km
track is 500 m). It is for development only: the lap and the times are
counted from the finish line as ever, so the first lap is short and its
time means nothing. See `motorust-engine/src/debug_start.rs`.

The release executable is self-contained: every file the game uses (the circuits, the bikes, the 3D models, the textures, the font, the art and the music), in the content packs (the engine's, `motorust-engine/assets/pack.txt`, and the game's over it, `assets/pack.txt`; see `motorust-engine/src/content.rs`), is built in by `build.rs`, so you do not need to copy the `assets/` folders to play (see [models.md](models.md)). A desktop development build (`cargo run`) reads the packs from the disk instead, and builds none of them in. The engine's tests (`cargo test -p motorust-engine`, its own crate) run on the engine's pack alone, so that nothing of the game's creeps into it. On Windows the release build opens without a console window (`windows_subsystem = "windows"` in `src/main.rs`); debug builds keep it so log output stays visible.

## Web version

The game also compiles to WebAssembly and runs in the browser with WebGL2, at <https://motorust.germade.dev/wasm/>, that no page links to.

### Building it locally

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --locked --version 0.2.129   # the wasm-bindgen version in Cargo.lock
web/build.sh                                                 # writes the page to dist/web
python3 -m http.server -d dist/web                           # then open http://localhost:8000/wasm/
```

`wasm-bindgen-cli` must have exactly the same version as the `wasm-bindgen` crate in `Cargo.lock`, or the generated bindings will not match the module. Check it with:

```sh
grep -A1 '^name = "wasm-bindgen"$' Cargo.lock
```

`web/build.sh [OUTPUT_DIR]` (default `dist/web`):

1. Runs `cargo build --release --target wasm32-unknown-unknown`.
2. Runs `wasm-bindgen --target web`, dropping the name and producers sections (the function names take almost as much space as the code).
3. Writes the game's files apart from the `.wasm` with the engine's `tools/web_pack.py` (found with `tools/engine_dir.sh`): `content.pack`, every file of the content packs (the game's over the engine's) but the songs, and the songs loose in `content/music/`. The `.wasm` has none built in (see [Size](#size)).
4. Copies `web/index.html` into the output folder with the size of the `.wasm` filled in (`WASM_BYTES`), so the progress bar works even when the server sends the file compressed without a length, and its SHA-256 (`WASM_SHA256`), which names the build (see [Caching the game](#caching-the-game)), and the same of `content.pack` (`CONTENT_BYTES`, `CONTENT_SHA256`).
5. Copies `web/setup.sh` into the output folder with the version of the build filled in, so the installer for Linux and macOS downloads the same release the page is publishing (see [The installer for Linux and macOS](#the-installer-for-linux-and-macos)).
6. Writes `version.txt`, the version the site publishes, which the desktop game reads to know whether it can update itself (see [Updating from the game](#updating-from-the-game)).

The result is the game's files (`index.html`, `motorust.js`, `motorust_bg.wasm`, `content.pack` and the songs in `content/`) plus the installer (`setup.sh`) and `version.txt`. The page's screenshots are in `web/images/` (one `track-<name>.jpg` for each track, 1280 × 720), copied with it.

### The page

The site has two pages. `web/index.html`, at its root, is the landing: the game shown and its desktop downloads, with nothing on it of the game in the browser. Its circuits are drawn from the game's own files by `tools/landing_tracks.py`, and its fonts are the site's own (`web/fonts/`).

`web/wasm/index.html`, at `/wasm/`, is the game in the browser, to try it: no page links to it and it asks search engines to leave it out, but anyone with the address can open it. It gives the game the whole window under a screen with a "Jugar" (*Play*) button. Only once it is pressed (or Enter or Space) does the page fetch the `.wasm` and `content.pack`, at once and with one progress bar, and the JavaScript glue (`motorust.js`, imported then). Before starting the game it leaves the bytes of `content.pack` in the global `motorustContent`, which the game takes (and deletes) the first time it needs a file (`motorust-engine/src/content.rs`). The songs are fetched by the game from `content/` (in `/wasm/`) only when one starts playing. It shows download progress ("Descargando el juego…", *Downloading the game…*), then "Preparando la pista…" (*Preparing the track…*) while the first frame builds the world. When the game is visible, `motorust-engine/src/web.rs` sets `data-motorust="ready"` on the page and the loading screen fades out. If the browser has no WebGL2, or the game fails before it is shown, the page displays the error instead.

### Caching the game

The browser keeps the `.wasm` and `content.pack` between visits, so reloading the tab starts the game without downloading it again:

- The page asks for `motorust_bg.wasm?v=<first 16 hex digits of its SHA-256>` (and `content.pack?v=…` alike). Each build has its own URL, so the server can let browsers keep the file for a year (`Cache-Control: immutable`, set in `functions/wasm/motorust_bg.wasm.js` and `functions/wasm/content.pack.js`) and no browser reuses an old build's `.wasm` with a new build's `motorust.js`.
- After downloading it, the page keeps a copy in [Cache Storage](https://developer.mozilla.org/docs/Web/API/CacheStorage) (cache `motorust-wasm`), each only if its SHA-256 matches the page's (`WASM_SHA256`, `CONTENT_SHA256`), and deletes the copies of older builds. On the next visit, once "Jugar" is pressed, the game comes from there (the page says "Ya descargado: empieza al momento" beforehand), even after a hard reload, which skips the HTTP cache.
- Cache Storage only exists on https and `localhost`, and the browser may refuse it (some private windows, no disk space) or clear it to free space. Then the page just downloads the game as before.

This is not WasmFS: WasmFS is Emscripten's file system for programs built with Emscripten, while motorust is built with `wasm32-unknown-unknown` and `wasm-bindgen`, and keeps its settings in `localStorage`.

### What changes in the browser

- The game fills the page. Under Options, the resolution choices are "Toda la página" (*Whole page*) or "Pantalla completa" (*Full screen*). Cmd+Enter and Alt+Enter both work.
- There is no FPS limit (the browser decides when to draw frames) and no Quit option (close the tab instead).
- Sound starts on the first key press or click: browsers do not allow audio before the user interacts with the page.
- Gamepads show up only after you press a button with the page open, for the same reason.
- Settings are saved in the browser's `localStorage` (key `motorust.ajustes`) instead of `ajustes.ron`.
- The terrain is computed on a single thread (there are no threads on the web), so preparing a track takes a bit longer than on the desktop.
- The grass, flowers and petals end at once where they stop being drawn instead of fading out (`fading_out` in `motorust-engine/src/world/detail.rs`). On WebGL2, Bevy 0.19 binds the table of distances its fading reads (a uniform buffer of 64 entries, 1024 bytes) with a minimum size of one entry (16 bytes); wgpu then refuses the pipeline of every mesh that fades (`pbr_opaque_mesh_pipeline`, group 0, binding 14) and the game quits before it shows.

### Known to fail

The game in the browser takes far more of the GPU's memory than it should: in Chrome on an M4 Pro (48 GB), the browser's GPU process went up to 47 GB in the menus and 93 GB as the race started, where Chrome gives up and the page is left blank (2026-12-28). Why is not known yet. Until it is, do not leave it running, and try it with nothing unsaved open.

Compiling for the web does not say whether it runs: the standard library's threads and `Instant` compile and then panic there. Use Bevy's `platform::time::Instant`, and do without threads where `target_arch = "wasm32"`.

### Size

Up to v0.0.18 every file of the content packs was built into the `.wasm`, which reached **201 MB** (about 62 MB of code, the rest models, textures and music). The browser had to download it whole before anything started, hold it twice or more in memory while compiling it, and give the game a linear memory with all of it inside: on many machines the tab took minutes to load or froze. Now the `.wasm` has none of them (measured at **68.8 MB**: 62.4 MB of code, 5.8 MB of Bevy's and the engine's own data), `content.pack` carries the models, textures, circuits and fonts (**52.3 MB**, mostly JPEG and vertex data, which compress little), downloaded beside it, and the eighteen songs (**72.1 MB**) are no longer downloaded before playing: each is fetched when it starts. The JavaScript glue is about 120 KB.

## Continuous integration

There are two workflows in `.github/workflows/`:

| Workflow | Runs on | What it does |
|---|---|---|
| [`build.yml`](#buildyml) | Push to `main`, every PR, manually, and called from `release.yml` | Format check, clippy, tests, and builds for four desktop targets and WebAssembly (in a PR, only checked). |
| [`release.yml`](#releaseyml) | Manually only | Bumps the version, builds everything, deploys the web version to Cloudflare Pages and creates a GitHub release. |

In a PR, a new push cancels the previous run of the same workflow.

### `build.yml`

1. **Tests, format and clippy** (Ubuntu): `cargo fmt --all --check`, `cargo clippy --all-targets -- -D warnings` (any warning fails the build) and `cargo test` (the engine's own tests run in its repository).
2. **Builds**, once the tests pass, with `cargo build --release --target <target>`; in a PR, only `cargo check --target <target>` (no code generated, so minutes instead of a release build with LTO), and nothing packaged. Every run also checks that the engine's sources are found where the packages take its credits from (`tools/engine_dir.sh`).

   | Build | Runner | Target |
   |---|---|---|
   | Linux x86_64 | `ubuntu-latest` | `x86_64-unknown-linux-gnu` |
   | Windows x86_64 | `windows-latest` | `x86_64-pc-windows-msvc` |
   | macOS Apple Silicon | `macos-latest` | `aarch64-apple-darwin` |
   | macOS Intel | `macos-latest` | `x86_64-apple-darwin` |
   | WebAssembly | `ubuntu-latest` | `wasm32-unknown-unknown` |

3. **Packaging** (not in a PR): each desktop build becomes `motorust-<version>-<target>.tar.gz` (a `.zip` on Windows) containing the executable, `README.md` and `CREDITS.md`. On macOS, both `motorust-<version>-<target>.tar.gz` (command-line binary) and `motorust-<version>-<target>-app.zip` (containing `Motorust.app` to launch directly from Finder without opening Terminal) are produced. The WebAssembly build becomes `motorust-<version>-wasm32-unknown-unknown.zip` containing the served files (`index.html`, `motorust.js`, `motorust_bg.wasm`), `README.md` and `CREDITS.md`. Each archive is uploaded as a run artifact named `motorust-<target>`, and the web folder is uploaded as `web-dist`. The version is the release version when `release.yml` calls the workflow (it is also written into `Cargo.toml`, so the executable carries it), and `dev-<short commit hash>` otherwise.

### `release.yml`

Started by hand from **Actions → Release → Run workflow**. Releases run one at a time, never in parallel.

1. Choose which part of the version to bump: `patch`, `minor` or `major`.
2. The workflow computes the new version from the latest `vX.Y.Z` tag. The repository's model releases (which hold the original 3D models, see [models.md](models.md)) are not `vX.Y.Z` tags, so they do not count. With no version tag yet, it starts from 0.0.0, so the first release is 0.0.1, 0.1.0 or 1.0.0. The run fails if the new tag already exists.
3. It builds every target with `build.yml` and that version.
4. It publishes the site (`web-dist`: the landing, and the WebAssembly build in `wasm/`) to <https://motorust.germade.dev>. The `.wasm` and `content.pack` are larger than the 25 MiB a Cloudflare Pages file may have, so they go to the R2 bucket with the desktop downloads, and `functions/wasm/motorust_bg.wasm.js` and `functions/wasm/content.pack.js` serve them from there. Everything else (the songs in `content/` among it) goes to Cloudflare Pages, after them, so the new page never asks for a build that is not there yet.
5. It updates `Cargo.toml` and `Cargo.lock` with the new version and commits them to `main`.
6. It downloads the archives, writes their SHA-256 sums to `SHA256SUMS.txt` and creates the GitHub release `vX.Y.Z` ("Motorust X.Y.Z") on `main` with the archives, the sums and notes generated by GitHub.

## Running a downloaded build

Download an archive from the website's downloads (`https://motorust.germade.dev/downloads/…`, or from a workflow run's artifacts) and extract it. To check it against the published sums:

```sh
sha256sum -c motorust-<version>-SHA256SUMS.txt --ignore-missing
```

- **macOS:** the executables are not signed. The first time, open the game with right-click → Open, or remove the quarantine flag with `xattr -d com.apple.quarantine motorust` (or on `Motorust.app`). Double-clicking `Motorust.app` opens the game directly without launching Terminal. macOS knows it for a racing game and turns its Game Mode on in fullscreen. On macOS the game also asks, while it runs, not to be napped, for its timers on time and for neither the display nor the Mac to sleep (what `caffeinate` does).
- **Windows:** the release build opens without a console window.
- **Linux:** run `./motorust` from the extracted folder.

## The installer for Linux and macOS

`web/setup.sh` is published with the site at <https://motorust.germade.dev/setup.sh> and installs the game from the terminal:

```sh
curl -fsSL https://motorust.germade.dev/setup.sh | bash
wget -qO- https://motorust.germade.dev/setup.sh | bash
```

It downloads `motorust-<version>-<target>.tar.gz` from `/downloads/` (the Pages function serves it from the R2 bucket, and answers 404 for a file that is not there), checks it against the sums published beside it (`motorust-<version>-SHA256SUMS.txt`, when the site has them), leaves the executable in `~/motorust/motorust` and links it into a directory of `$PATH` (`~/.local/bin` when it is there, otherwise the first writable one) so the game runs with `motorust`. Run it again and it offers to update or uninstall. It also takes `--install`, `--update`, `--uninstall`, `--dir` and `--version`.

`web/build.sh` writes the version of the build into the script (the `__MOTORUST_VERSION__` placeholder), so the installer always downloads the release the site is publishing, and copies it to `dist/web/setup.sh`.

## Updating from the game

A release build of the game on the desktop updates itself (the engine's `src/updater.rs`), from where `updates` in `assets/game.ron` says the releases are:

- `latest`: `https://motorust.germade.dev/version.txt`, written by `web/build.sh`;
- `archive`: `https://motorust.germade.dev/downloads/motorust-{version}-{target}`, the archives `release.yml` uploads (`.zip` on Windows, `-app.zip` for the macOS app, `.tar.gz` otherwise);
- `sums`: `https://motorust.germade.dev/downloads/motorust-{version}-SHA256SUMS.txt`, the archives' SHA-256 sums, which `release.yml` uploads beside them before it deploys the site (so they are there by the time `version.txt` says the release is out).

Everything the game updates from is on the game's own site: the engine is only a library, with no site or binaries of its own.

As it starts, it reads `latest`; if it is newer, the version on the start menu says so, and U downloads the archive, checks it against its sum (nothing is touched if it does not match), unpacks it beside the game, puts the executable (or the app) aside as `<name>.old`, moves the new one into its place and restarts it. What was put aside is removed at the next start. `MOTORUST_NO_UPDATES` in the environment keeps the game from looking; a development build never does.
