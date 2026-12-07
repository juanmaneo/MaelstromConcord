// Oracle driver for the Coriolis FLUTE 3.1 library (Coriolis v2.5.4,
// flute/src/3.1, commit e5baf38a394a81eddf2337dc3779161e321a60b4).
//
// Usage: driver <lut_dir> <seed> <count> <min_degree> <max_degree> <range> [allow_duplicates] [accuracy]
//
// Writes deterministic fixture records to stdout. Each net has pin coordinates
// in [0, range) and an accuracy cycling through 1..5. Pins are distinct unless
// allow_duplicates is 1, which is needed to exercise REMOVE_DUPLICATE_PIN.
// Records are the input points followed by the oracle outputs of flute_wl()
// and flute().
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <set>
#include <utility>
#include <vector>

#include "flute.h"

using namespace Flute;

namespace {

uint64_t g_state = 0;

uint64_t next_random() {
  uint64_t z = (g_state += 0x9e3779b97f4a7c15ULL);
  z = (z ^ (z >> 30)) * 0xbf58476d1ce4e5b9ULL;
  z = (z ^ (z >> 27)) * 0x94d049bb133111ebULL;
  return z ^ (z >> 31);
}

}  // namespace

int main(int argc, char **argv) {
  if (argc != 7 && argc != 8 && argc != 9) {
    std::fprintf(stderr,
                 "usage: %s <lut_dir> <seed> <count> <min_degree> "
                 "<max_degree> <range> [allow_duplicates] [accuracy]\n",
                 argv[0]);
    return 2;
  }
  bool allow_duplicates = argc >= 8 && std::atoi(argv[7]) != 0;
  std::string lut_dir = argv[1];
  g_state = std::strtoull(argv[2], nullptr, 10);
  int count = std::atoi(argv[3]);
  int min_degree = std::atoi(argv[4]);
  int max_degree = std::atoi(argv[5]);
  uint64_t range = std::strtoull(argv[6], nullptr, 10);
  int fixed_accuracy = argc == 9 ? std::atoi(argv[8]) : 0;

  readLUT(lut_dir);

  for (int net = 0; net < count; ++net) {
    int degree = min_degree + static_cast<int>(next_random() %
                                               (max_degree - min_degree + 1));
    int acc = fixed_accuracy > 0 ? fixed_accuracy : 1 + net % 5;
    std::vector<DTYPE> x(degree), y(degree);
    std::set<std::pair<DTYPE, DTYPE>> seen;
    for (int i = 0; i < degree;) {
      DTYPE px = static_cast<DTYPE>(next_random() % range);
      DTYPE py = static_cast<DTYPE>(next_random() % range);
      if (!seen.insert({px, py}).second && !allow_duplicates) continue;
      x[i] = px;
      y[i] = py;
      ++i;
    }

    std::printf("NET %d acc=%d d=%d\n", net, acc, degree);
    for (int i = 0; i < degree; ++i)
      std::printf("P %lld %lld\n", (long long)x[i], (long long)y[i]);

    std::vector<DTYPE> xw(x), yw(y);
    DTYPE wl = flute_wl(degree, xw.data(), yw.data(), acc);
    std::printf("WL %lld\n", (long long)wl);

    std::vector<DTYPE> xt(x), yt(y);
    Tree tree = flute(degree, xt.data(), yt.data(), acc);
    std::printf("TREE deg=%d len=%lld\n", tree.deg, (long long)tree.length);
    for (int b = 0; b < 2 * tree.deg - 2; ++b)
      std::printf("B %lld %lld %d\n", (long long)tree.branch[b].x,
                  (long long)tree.branch[b].y, tree.branch[b].n);
    std::printf("WT %lld\n", (long long)wirelength(tree));
  }
  return 0;
}
