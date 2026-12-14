/* CPU + MatMul: a toroidal cellular automaton. Press R to reseed.
 * sdk/build.sh examples/c/hucre.c */
#include <makine.h>

enum { W = 32, H = 20 };
static uint8_t cells[2][H][W];

/* The four low bits are orthogonal neighbours, the high bits diagonal. */
static uint32_t neighbours(uint8_t board[H][W], int x, int y) {
    int l = (x + W - 1) % W, r = (x + 1) % W;
    int u = (y + H - 1) % H, d = (y + 1) % H;
    return board[y][l] | board[y][r] << 1 | board[u][x] << 2 | board[d][x] << 3 |
           board[u][l] << 4 | board[u][r] << 5 | board[d][l] << 6 | board[d][r] << 7;
}

int main(void) {
    int page = 0, seed = 1;
    for (;;) {
        int pressed, key;
        while ((key = mk_key(&pressed)) != 0)
            if (pressed && (key == 'r' || key == 'R')) seed = 1;
        if (seed) {
            for (int y = 0; y < H; y++)
                for (int x = 0; x < W; x++)
                    cells[page][y][x] = (MK_RANDOM & 3) == 0;
            seed = 0;
        }
        for (int y = 0; y < H; y++) {
            for (int x = 0; x < W; x += 4) {
                uint32_t rows = 0;
                for (int k = 0; k < 4; k++)
                    rows |= neighbours(cells[page], x + k, y) << (8 * k);
                /* Column 0 counts all neighbours, column 1 only orthogonal ones. */
                uint32_t out = mk_matmul(rows, 0x0fff);
                for (int k = 0; k < 4; k++, out >>= 4) {
                    int n = out & 15, sides = (out >> 16) & 15;
                    int alive = n == 3 || (n == 2 && cells[page][y][x+k]);
                    cells[page ^ 1][y][x+k] = alive;
                    uint32_t color = alive ? (sides >= 2 ? 0xf0aa68 : 0x78d68c) : 0x0e1e18;
                    for (int j = 0; j < 9; j++)
                        for (int i = 0; i < 9; i++)
                            MK_SCREEN[(10*y+j)*MK_SCREEN_W + 10*(x+k)+i] = color;
                }
            }
        }
        mk_show();
        page ^= 1;
    }
}
