// Oracle driver for the FLUTE leaf routines (Coriolis v2.5.4, flute/src/3.1):
// nearest-neighbor octants (neighbors.cpp) and the Prim MST (mst2.cpp).
//
// Usage: leaves <seed> <count> <min_points> <max_points> <range>
//
// Writes one record per net: `NET i n=N`, then the points `P x y`, then the
// eight neighbor slots of each point `NN k o0 ... o7` (-1 for none), then the
// MST parent of each point `PARENT p0 ... p(n-1)`. Points are distinct.
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <set>
#include <utility>
#include <vector>

#include "dist.h"
#include "global.h"
#include "mst2.h"
#include "neighbors.h"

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
  if (argc != 6) {
    std::fprintf(stderr,
                 "usage: %s <seed> <count> <min_points> <max_points> <range>\n",
                 argv[0]);
    return 2;
  }
  g_state = std::strtoull(argv[1], nullptr, 10);
  int count = std::atoi(argv[2]);
  int min_points = std::atoi(argv[3]);
  int max_points = std::atoi(argv[4]);
  uint64_t range = std::strtoull(argv[5], nullptr, 10);

  for (int net = 0; net < count; ++net) {
    int n = min_points + static_cast<int>(next_random() %
                                          (max_points - min_points + 1));
    std::vector<Point> pt;
    std::set<std::pair<long, long>> seen;
    while (static_cast<int>(pt.size()) < n) {
      long x = static_cast<long>(next_random() % range);
      long y = static_cast<long>(next_random() % range);
      if (!seen.insert({x, y}).second) continue;
      pt.push_back(Point{x, y});
    }

    std::printf("NET %d n=%d\n", net, n);
    for (const Point &p : pt) std::printf("P %ld %ld\n", p.x, p.y);

    mst2_package_init(n);
    std::vector<nn_array> nn(n);
    dq_nearest_neighbors(n, pt.data(), nn.data());
    for (int i = 0; i < n; ++i) {
      std::printf("NN %d", i);
      for (int oct = 0; oct < 8; ++oct) std::printf(" %ld", nn[i][oct]);
      std::printf("\n");
    }

    std::vector<long> parent(n, 0);
    mst2(n, pt.data(), parent.data());
    std::printf("PARENT");
    for (int i = 0; i < n; ++i) std::printf(" %ld", parent[i]);
    std::printf("\n");
    mst2_package_done();
  }
  return 0;
}
