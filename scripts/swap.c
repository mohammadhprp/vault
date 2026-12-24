#include <stdio.h>

// Exchange both app directories atomically on the same macOS volume.
int main(int argc, char **argv) {
    return argc != 3 || renamex_np(argv[1], argv[2], RENAME_SWAP) != 0;
}
