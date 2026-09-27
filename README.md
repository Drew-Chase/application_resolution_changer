# Application Resolution Changer (`arc`)

A small Windows command-line tool that **changes your display resolution, launches an
application, waits for it to close, and then restores your original resolution.**

It's handy for launching games or programs that run best at a specific resolution
without permanently changing your desktop settings — when the program exits, your
display goes back to exactly how it was.

> **Platform:** Windows only. It uses the Win32 GDI display APIs
> (`ChangeDisplaySettingsExW`, `EnumDisplaySettingsExW`, `EnumDisplayDevicesW`).

---

## Installation

### Build from source

You'll need a [Rust toolchain](https://rustup.rs/) (Rust 2024 edition, i.e. Rust
1.85 or newer).

```sh
cargo build --release
```

The compiled binary is produced at:

```
target/release/arc.exe
```

Copy `arc.exe` somewhere on your `PATH` (or run it by full path). The examples below
assume `arc` is on your `PATH`.

---

## Usage

```
arc [OPTIONS] [COMMAND]
```

- `COMMAND` — path to the executable to launch after the resolution is changed.
- When `COMMAND` exits, the original resolution is automatically restored.

### Options

| Option              | Alias                   | Description                                                                       |
|---------------------|-------------------------|-----------------------------------------------------------------------------------|
| `--width <WIDTH>`   |                         | Width (in pixels) to set the display to before launching.                         |
| `--height <HEIGHT>` |                         | Height (in pixels) to set the display to before launching.                        |
| `--display <INDEX>` | `-d`, `-m`, `--monitor` | Which display to change (see `--list-displays`). Defaults to the primary display. |
| `--list-displays`   |                         | List all connected displays, their IDs, and current resolutions, then exit.       |
| `--json`            |                         | With `--list-displays`, output the list as JSON.                                  |
| `-h`, `--help`      |                         | Print help.                                                                       |
| `-V`, `--version`   |                         | Print version.                                                                    |

`--width` and `--height` are required when launching an application. `--width`,
`--height`, and `--display` all require a `COMMAND` to be given.

---

## Examples

### List your displays

```sh
arc --list-displays
```

```
Display settings:
0 - 3840x2160
1 - 1920x1080
```

The number on the left is the **display ID** you pass to `--display`.

### List displays as JSON

```sh
arc --list-displays --json
```

```json
{
  "0": {
    "width": 3840,
    "height": 2160
  },
  "1": {
    "width": 1920,
    "height": 1080
  }
}
```

### Launch a game at 1920×1080 on the primary display

```sh
arc --width 1920 --height 1080 "C:\Games\MyGame\game.exe"
```

or with steam:
```
arc --width 1920 --height 1080 %command%
```

`arc` switches the primary display to 1920×1080, starts `game.exe`, waits for it to
close, and then restores your previous resolution.

### Launch on a specific monitor

```sh
arc --width 2560 --height 1440 --display 1 "C:\Games\MyGame\game.exe"
```

The `--display 1` targets the display with ID `1` from `--list-displays`. The same
display is used both to apply the new resolution and to restore the original one.

---

## How it works

1. Reads the target display's **current** resolution and saves it.
2. Applies the requested `--width` × `--height` resolution.
3. Spawns `COMMAND` and blocks until that process exits.
4. Restores the display to the resolution captured in step 1.

Because the tool waits for the launched program and only restores afterward, keep the
`arc` process running for the whole session — closing it early will skip the restore
step.

---

## Notes & limitations

- **Executable path only.** `COMMAND` is the program to run; passing extra arguments
  through to the launched program is not currently supported.
- **Supported resolutions only.** If the requested resolution isn't supported by the
  display, the underlying Windows call fails and `arc` exits with an error without
  launching the program.
- The `--display` index comes from `--list-displays`; only displays currently attached
  to the desktop are listed and selectable.
