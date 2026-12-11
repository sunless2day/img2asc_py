# note: AI generated because I'm lazy

from typing import Final, final

CHAR_ASPECT: Final[float]
"""the default character aspect ratio"""

RAMP: Final[list[str]]
"""the default characters, `[' ', '░', '▒', '▓', '█']`"""

class ImageError(Exception):
    """base exception o algo"""

class FileFormatError(ImageError):
    """when the file format isn't supported or known"""

class CorruptDataError(ImageError):
    """data the decoding library couldn't even figure out"""

class LimitError(ImageError):
    """the input file was simply too large"""

@final
class GrayImage:
    """a resized grayscale image returned by `load`. pass it to `pixels_to_string`"""

def load(path: str, width: int, char_aspect: float = ...) -> GrayImage:
    """load an image, resize it to `width` columns, and convert it to grayscale.

    use this together with `pixels_to_string` to render the same image with
    several ramps without decoding it again.

    - `path`: path to the image file.
    - `width`: output width in characters.
    - `char_aspect`: width-to-height ratio of one terminal character, used to
      keep the image's proportions. defaults to `CHAR_ASPECT`.
    """

def pixels_to_string(img: GrayImage, ramp: str = ...) -> str:
    """render a `GrayImage` returned by `load` as text.

    - `img`: the image to render.
    - `ramp`: the characters to draw with, ordered from darkest pixel to
      brightest. must not be empty. defaults to `RAMP`.
    """

def image_to_ascii(path: str, width: int, char_aspect: float = ..., ramp: str = ...) -> str:
    """load an image and convert it to text in one call. each line of the result ends with `\\n`.

    - `path`: path to the image file.
    - `width`: output width in characters.
    - `char_aspect`: width-to-height ratio of one terminal character, used to
      keep the image's proportions. lower it if the output looks stretched
      vertically, raise it if it looks squashed. defaults to `CHAR_ASPECT`.
    - `ramp`: the characters to draw with, ordered from darkest pixel to
      brightest. must not be empty. defaults to `RAMP`.
    """
