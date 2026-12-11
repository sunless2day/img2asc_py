# img2asc

turn images into unicode block-character art (despite the name hinting towards ASCII. it's called marketing), from Python. a thin binding over the Rust [`img2asc`](https://github.com/sunless2day/img2asc) crate: decoding and resizing run in compiled Rust, so it is ***fast***.

```text
▓▓▓▓▓▓▓▓▓▓▓▓▒▒▒▒▒▒▒▒▒▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▒▒░░░░░░▒▒▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓
▓▓▓▓▓▓▓▓▓▓▓▒▒▓██████▓▓▒▒▒▒▒▒▒▒▒▒▒▒▒░░░░░░░░░░░░▒▓▓▒▒▒▒▒▒▒▒▒▒▒▓▓▓▓▓▓▓▓▓
▓▓▓▓▓▓▓▓▓▓▒░▓███████████▓▓▓▓▓▓▓▓▓▒░░░░░░░░░░░░░░▒▒▓▓▓██████▓░▒▓▓▓▓▓▓▓▓
▓▓▓▓▓▓▓▓▓▓▒░████████████████████▓░░░░░░░░░░░░░░░▒▒▓█████████▓░▓▓▓▓▓▓▓▓
▓▓▓▓▓▓▓▓▓▓▒░▓▓██████████████████▓░░░░░░░░░░░░░░░░░░░░▒▒░▒▒▒▓▒░▓▓▓▓▓▓▓▓
▓▓▓▓▓▓▓▓▓▒▒▒█████████████████████▓░░░░░░░░░░░░░░░░░░ ░░░░░░░░▒▓▓▓▓▓▓▓▓
▓▓▓▓▓▓▓▓▒▒██████████████████████████▓▓▓▓▓▓▓▒░░░░░░░ ░░ ░░░░░░░▓▓▓▓▓▓▓▓
▓▓▓▓▓▓▒▒███████████████████████████████████████▓░░░░░░░░░░░░░░▓▓▓▓▓▓▓▓
▓▓▓▓▓▒░▓█████████████████████████████████████████▓▒░░░░░░░▒▓█▒▒▓▓▓▓▓▓▓
▓▒▒▒▒▒░███████▓▓▓▓▒▓██████████████████████████████████████████▓▓███▓▓▓
▓▓▓▓▓▒░██████▓░▒▓▒░░▓████████████████████▓▓▓▒▒▓███████████████░▓▓█████
▓▓▒▒▒▒░▓█████▒▒▒▒▒▒▒████████████████████▒▒▓▓░░░▓██████████▓▓▓▒░▒▒▒▒▒▓█
▓▓▓▓▓▓▒░████▓▓▒▒▓▒▒███████▒▒▒▒▒▒█████████▒▒▓▒▓▓▓█████████▓███░▒███████
▓▓▓▓▓▒▒░░▓██████████████▓▓▒▒▒▓▓▓▓▓▓▓▓▓▓██▒▒▓▒▓▒▓███████████▓░▒▒▒▓▓████
▓▓▓▓▓▓▓▓▓▓▒▓████████▓▒▓▓▓███▒▒▓▒▓█████▒▒███████████████▓▓▓▓▒▓███▓█████
██▓▓▓▓▓▓▓▓▓▓▓▓▒▒▓▓▓▓▒░▓█████▒▓▓▒▓████▓▒▒▒██████████████▓▒▒▒▒▒▓▓███████
█████▓▓▓▓▓▓▓▓▓▓▓▓▓▓▒░▒▓▓█▓▒░▒▓▓▓▒░░▒▓▓██▒░▓▓▓▓▓▓▓▓▓▒▓█▓▓▓▓▓▓▓▓▓▓▓█████
██████▓▓▓▓▓▓▓▓▓▓▓▓▓▓▒▒▓▒▒░░▒▓▓▓▓▒░░░░▒▒▒▒░░▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓████
██████▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▒░░░░░░▒░░░░░░░▒░░░░░░░▓████████▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓██
```

---

## Installation

```sh
pip install img2asc
```

prebuilt wheels are available for Linux, macOS and Windows on CPython 3.8+. no Rust toolchain needed here.

---

## Quick start

```python
import img2asc

print(img2asc.image_to_ascii("photo.png", 80), end="")
```

`80` is the output width in characters. the height is calculated automatically to keep the image's proportions.

---

## API

### `image_to_ascii(path, width, char_aspect=CHAR_ASPECT, ramp=RAMP) -> str`

load an image and convert it to text in one call. each line of the result ends with `\n`.

- `path`: path to the image file.
- `width`: output width in characters.
- `char_aspect`: width-to-height ratio of one terminal character, used to keep the image's proportions. lower it if the output looks stretched vertically, raise it if it looks squashed.
- `ramp`: the characters to draw with, ordered from darkest pixel to brightest. must not be empty.

```python
img2asc.image_to_ascii("photo.png", 100, ramp=" .:-=+*#%@")
```

### `load(path, width, char_aspect=CHAR_ASPECT) -> GrayImage`

load an image, resize it to `width` columns, and convert it to grayscale. use this together with `pixels_to_string` to render the same image with several ramps without decoding it again.

### `pixels_to_string(img, ramp=RAMP) -> str`

render a `GrayImage` returned by `load` as text.

```python
img = img2asc.load("photo.png", 80)

blocks = img2asc.pixels_to_string(img)
classic = img2asc.pixels_to_string(img, " .:-=+*#%@")
```

### Constants

- `CHAR_ASPECT`: the default character aspect ratio.
- `RAMP`: the default characters, `[' ', '░', '▒', '▓', '█']`.

---

## Supported formats

PNG, JPEG, GIF and WebP. the format is first detected from the file's contents, otherwise it falls back to its extension.

---

## Errors

multiple things can go wrong when decoding an image, so problems with the image itself raise exceptions that inherit from `img2asc.ImageError`:

| Exception          | Raised when                                        |
| ------------------ | -------------------------------------------------- |
| `FileFormatError`  | the format is unknown or not supported             |
| `CorruptDataError` | the image data is invalid or the file is truncated |
| `LimitError`       | the image is too large to decode                   |
| `ImageError`       | any other image error                              |

problems reading the file raise Python's standard `OSError` subclasses (`FileNotFoundError`, `PermissionError`, `IsADirectoryError`, ...). an empty `ramp` raises `ValueError`.

```python
try:
    art = img2asc.image_to_ascii(path, 80)
except FileNotFoundError:
    print(f"no such file: {path}")
except img2asc.FileFormatError:
    print("supported formats: png, jpeg, gif and webp")
except (img2asc.ImageError, OSError) as e:
    print(f"could not convert image: {e}")
```
