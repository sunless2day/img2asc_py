from img2asc import image_to_ascii
from sys import argv

RED = "\x1b[1;31m"
GREEN = "\x1b[1;32m"
BLUE = "\x1b[1;34m"
DEFAULT = "\x1b[39m"
RESET = "\x1b[0m"


args = argv[1:]

if len(args) != 2:
    print(f"{GREEN}usage: {DEFAULT}img2asc {BLUE}<path_to_image> <image_width>{RESET}")
    exit(1)

path = args[0]

try:
    img_width = int(args[1])
except ValueError:
    print(f"{RED}ERROR: {DEFAULT}invalid input: {args[1]}{RESET}")
    exit(1)

if not (0 < img_width <= 2**32 - 1):
    print(f"{RED}ERROR: {DEFAULT}value must be a valid unsigned 32-bit integer above 0{RESET}")
    exit(1)

try:
    print(image_to_ascii(path, img_width), end="")
except Exception as e:
    print(f"{RED}ERROR: {RESET}{e}")
