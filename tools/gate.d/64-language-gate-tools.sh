set -euo pipefail

bin="$PWD/target/language-gate-tools/bin"
mkdir -p "$bin"
for name in bash dirname readlink; do
  ln -sf "$(command -v "$name")" "$bin/$name"
done

red=0
for entry in "kotlin kotlinc" "php php" "swift swift" "vb dotnet"; do
  set -- $entry
  script="$1/gate.sh"
  tool="$2"
  output="$bin/$1.out"
  set +e
  PATH="$bin" bash "$PWD/$script" >"$output" 2>&1
  status=$?
  set -e
  if [ "$status" -ne 1 ] || ! grep -Fxq "MISSING TOOL: $tool" "$output"; then
    echo "Language gate tool check failed: $script (status $status, expected MISSING TOOL: $tool)" >&2
    cat "$output" >&2
    red=1
  fi
  if grep -q 'S[K]IPPED' "$script"; then
    echo "Language gate tool check failed: skipped check in $script" >&2
    red=1
  fi
done

if [ "$red" -ne 0 ]; then
  exit 1
fi
echo "Language gate scripts fail with named missing tools"
