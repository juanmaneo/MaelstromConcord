#!/bin/sh
# Builds the pinned Coriolis FLUTE oracle driver into target/flute-oracle/<variant>.
#
# Variants: base (default), local_refinement, remove_duplicate_pin. FLUTE sets
# LOCAL_REFINEMENT and REMOVE_DUPLICATE_PIN with unconditional #defines in
# flute.h, so variants are built from a patched copy of that header.
set -eu

variant="${1:-base}"
root="$(cd "$(dirname "$0")/../../.." && pwd)"
src="$root/target/coriolis-v2.5.4/flute/src/3.1"
build="$root/target/flute-oracle/$variant"

if [ ! -f "$src/flute.cpp" ]; then
  echo "missing oracle sources: $src (run the Coriolis v2.5.4 checkout first)" >&2
  exit 1
fi

rm -rf "$build"
mkdir -p "$build/share/flute/3.1"
for header in flute.h global.h dist.h dl.h err.h heap.h mst2.h neighbors.h; do
  cp "$src/$header" "$build/"
done
cp "$src/POWV9.dat" "$src/POST9.dat" "$build/share/flute/3.1/"

case "$variant" in
  base) ;;
  local_refinement)
    sed -i 's/^#define LOCAL_REFINEMENT 0/#define LOCAL_REFINEMENT 1/' "$build/flute.h"
    ;;
  remove_duplicate_pin)
    sed -i 's/^#define REMOVE_DUPLICATE_PIN 0/#define REMOVE_DUPLICATE_PIN 1/' "$build/flute.h"
    ;;
  *)
    echo "unknown variant: $variant" >&2
    exit 2
    ;;
esac

for source in dist dl err heap mst2 neighbors flute flute_mst; do
  cp "$src/$source.cpp" "$build/"
done
cp "$root/tests/oracle/flute/driver.cpp" "$root/tests/oracle/flute/leaves.cpp" "$build/"

g++ -O3 -std=gnu++14 -I"$build" -o "$build/driver" \
  "$build/driver.cpp" "$build/dist.cpp" "$build/dl.cpp" "$build/err.cpp" \
  "$build/heap.cpp" "$build/mst2.cpp" "$build/neighbors.cpp" \
  "$build/flute.cpp" "$build/flute_mst.cpp"
g++ -O3 -std=gnu++14 -I"$build" -o "$build/leaves" \
  "$build/leaves.cpp" "$build/dist.cpp" "$build/err.cpp" \
  "$build/heap.cpp" "$build/mst2.cpp" "$build/neighbors.cpp"
echo "$build/driver"
echo "$build/leaves"
