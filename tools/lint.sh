#!/bin/sh
# Lint of the languages other than Rust and Python: tools/lint.sh [--all | --list | LANGUAGE ...]
# With no argument it takes the languages whose folder has a change that no shared branch has. It builds nothing.
# A missing tool is an error. The gate runs it with --all.
set -u
cd "$(dirname "$0")/.." || exit 1
for place in "$HOME/.local/bin" "$HOME/.local/opt/gnatcheck/gate-bin" "$HOME/.local/rlang/bin" "$HOME/perl5/bin"; do
    PATH="$PATH:$place"
done
export PATH LC_ALL=C.UTF-8
JS=${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}/node_modules
PATH="$JS/.bin:$PATH"
export PATH
OUT=$(mktemp -d) || exit 1
trap 'rm -rf "$OUT"' EXIT
COBOL_FORM=-free
LANGUAGES="capi wasm go ada r java csharp fortran cobol perl matlab excel excel-xll kotlin php swift vb"

# The files with a change: commits that only this branch and its own task branch have, and the working tree.
changed() {
    git log --format= --name-only HEAD --not --exclude='origin/task/*' --remotes=origin
    git diff --name-only HEAD
    git ls-files --others --exclude-standard
}

files() { # files FOLDER PATTERN...: the files of the repository below the folder
    folder=$1; shift
    for pattern in "$@"; do git ls-files --cached --others --exclude-standard -- "$folder/$pattern"; done | sort -u
}

lint_capi() {
    bash -euo pipefail -s -- "$OUT" "$JS" <<'LINT_BODY'
OUT=$1
JS_TOOLS=${2%/node_modules}
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
if [ -z "$C_FILES" ]; then echo "SKIPPED: no C files"
else
  W="-Wall -Wextra -Wpedantic -Werror"
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC
  cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES
fi
LINT_BODY
}

lint_wasm() {
    for f in $(files wasm '*.js' '*.mjs'); do node --check "$f" || return 1; done
    if [ -d tools/lint ]; then tsc -p tools/lint/tsconfig.lint.json || return 1; fi
    type_check wasm
}

type_check() { # each TypeScript project below the folder
    for p in $(files "$1" 'tsconfig*.json' '*/tsconfig*.json'); do tsc --noEmit -p "$p" || return 1; done
}

lint_go() {
    bash -euo pipefail -s -- "$OUT" "$JS" <<'LINT_BODY'
OUT=$1
JS_TOOLS=${2%/node_modules}
for tool in gofumpt goimports; do
  out=$("$tool" -l go)
  if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
done
LINT_BODY
}

lint_ada() {
    bash -euo pipefail -s -- "$OUT" "$JS" <<'LINT_BODY'
OUT=$1
JS_TOOLS=${2%/node_modules}
ADA_OBJ="$PWD/target/ada"
ADA_LIB=ada/ricemath_graph_invariants.gpr
mkdir -p "$ADA_OBJ"
gnatformat --check -P "$ADA_LIB" -XRICEMATH_ADA_OBJ="$ADA_OBJ"
gnatcheck -P "$ADA_LIB" -XRICEMATH_ADA_OBJ="$ADA_OBJ" -o "$ADA_OBJ/gnatcheck.out" -rules -from="$PWD/ada/gnatcheck.rules"
LINT_BODY
}

lint_r() {
    Rscript -e 'for (f in list.files("r", "[.]R$", recursive = TRUE, full.names = TRUE)) parse(f)' >/dev/null || return 1
    Rscript -e 'e <- new.env(); for (f in list.files("r/R", full.names = TRUE)) sys.source(f, e)
        x <- character(); codetools::checkUsageEnv(e, report = function(m) x <<- c(x, m), suppressLocalUnused = FALSE)
        x <- grep("no visible|C_", x, value = TRUE, invert = TRUE); cat(x, sep = ""); quit(status = length(x) > 0)'
}

lint_java() {
    nice -n 10 javac --release 22 -Xlint:all -Werror -d "$OUT/java" java/src/main/java/com/ricemath/graphinvariants/*.java || return 1
    nice -n 10 javac --release 22 -Xlint:all -Werror -cp "$OUT/java" -d "$OUT/java-test" java/src/test/java/com/ricemath/graphinvariants/*.java || return 1
    nice -n 10 javadoc --release 22 -quiet -Xdoclint:all -Werror -d "$OUT/javadoc" java/src/main/java/com/ricemath/graphinvariants/*.java
}

lint_csharp() {
    DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 dotnet format whitespace csharp --folder --verify-no-changes
}

lint_fortran() {
    todo=$(files fortran 'src/*.f90')
    while [ -n "$todo" ]; do
        wait=
        for f in $todo; do
            gfortran -std=f2018 -ffree-line-length-none -Wall -Wextra -Wimplicit-interface -Werror -fsyntax-only -J "$OUT" -I "$OUT" "$f" 2>"$OUT/diagnostic" || wait="$wait $f"
        done
        [ "$wait" != " $todo" ] && [ "$(echo $wait)" != "$(echo $todo)" ] || { cat "$OUT/diagnostic" >&2; return 1; }
        todo=$wait
    done
}

lint_cobol() {
    books=$(files cobol '*.cpy' | sed 's|/[^/]*$||; s|^|-I |' | sort -u)
    for f in $(files cobol '*.cbl' '*.cob'); do
        cobc -fsyntax-only -Wall -Werror $COBOL_FORM $books "$f" || return 1
    done
}

lint_perl() {
    bash -euo pipefail -s -- "$OUT" "$JS" <<'LINT_BODY'
OUT=$1
JS_TOOLS=${2%/node_modules}
perl_sources() {
  find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) -print0
}
while IFS= read -r -d '' f; do
  perl -Iperl/lib -c "$f"
  if [[ "$f" == *.pm ]]; then
    if ! out=$(podchecker -warnings -warnings "$f" 2>&1); then
      printf '%s\n' "$out"; exit 1
    fi
    if [[ "$out" == *WARNING* || "$out" == *ERROR* ]]; then
      printf '%s\n' "$out"; exit 1
    fi
  fi
done < <(perl_sources)

while IFS= read -r -d '' f; do
  perl -ne '
    if (/\#\#\s*no\s+critic\b/x) {
      if (!/\#\#\s+no\s+critic\s+\(
            [A-Za-z_]\w*(?:::\w+)+
            (?:\s*,\s*[A-Za-z_]\w*(?:::\w+)+)*
            \)\s+--\s+\S[^\r\n]*\s*\z/x) {
        die "$ARGV:$.: lint exception needs a named policy and -- reason\n";
      }
    }
  ' "$f"
done < <(find perl -type f -print0)
while IFS= read -r -d '' f; do
  perlcritic --profile perl/.perlcriticrc "$f"
done < <(perl_sources)

while IFS= read -r -d '' f; do
  perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -
done < <(perl_sources)

LINT_BODY
}

lint_matlab() {
    bash -euo pipefail -s -- "$OUT" "$JS" <<'LINT_BODY'
OUT=$1
JS_TOOLS=${2%/node_modules}
MATLAB_START=$SECONDS
python3 -I -c 'import pathlib, re, sys
bad = [(str(p), i) for p in pathlib.Path("matlab").rglob("*.m")
       for i, line in enumerate(p.read_text().splitlines(), 1)
       if ("mh:ignore_style" in line and not re.search(r"mh:ignore_style -- \S", line))
       or ("pragma Justify" in line and not re.search(r"Justify\([^,]+,[^,]+,\s*\"[^\"\n]*\S[^\"\n]*\"\s*\);", line))]
for p, i in bad: print(f"{p}:{i}: MATLAB lint exception requires a reason")
sys.exit(bool(bad))'
for tool in mh_style mh_lint mh_metric; do
  if "$tool" --help | grep -q -- --ci; then "$tool" --single --ci matlab/; else "$tool" --single matlab/; fi
done
printf 'MATLAB miss_hit: %s s\n' "$((SECONDS - MATLAB_START))"
MATLAB_START=$SECONDS
MATLAB_INC=(-Icapi/include -Imatlab/src -Imatlab/generated -isystem "$(mkoctfile -p OCTINCLUDEDIR)")
MATLAB_WARN=(-Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer)
gcc -std=c99 "${MATLAB_WARN[@]}" "${MATLAB_INC[@]}" -c matlab/src/mex_core.c -o /dev/null
clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 "${MATLAB_INC[@]}"
cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet -U__cplusplus "${MATLAB_INC[@]:0:3}" -I "$(mkoctfile -p OCTINCLUDEDIR)" matlab/src/mex_core.c
printf 'MATLAB C lint: %s s\n' "$((SECONDS - MATLAB_START))"
LINT_BODY
}

lint_excel() {
    bash -euo pipefail -s -- "$OUT" "$JS" <<'LINT_BODY'
OUT=$1
JS_TOOLS=${2%/node_modules}
tsc -p excel/tsconfig.json --noEmit
tsc --strict --noEmit --target ES2022 --module NodeNext --erasableSyntaxOnly --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.test.ts
# Exceptions require a named rule and an explanation.
while IFS= read -r -d '' f; do
  perl -ne 'if (/eslint-disable/ && !m{^\s*// eslint-disable-next-line [\w@/.-]+(?:,\s*[\w@/.-]+)* -- \S[^\r\n]*$}) { die "$ARGV:$.: lint exception needs a named rule and -- reason\n"; }' "$f"
done < <(find excel -type f -print0)
eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
prettier --config excel/package.json --check excel
LINT_BODY
}

lint_excel_xll() {
    bash -euo pipefail -s -- "$OUT" "$JS" <<'LINT_BODY'
OUT=$1
JS_TOOLS=${2%/node_modules}
clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c -- --target=x86_64-w64-mingw32 -std=c11 -isystem /usr/x86_64-w64-mingw32/include -Icapi/include -Iexcel-xll/src
cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c
LINT_BODY
}

lint_kotlin() {
    nice -n 10 javac --release 22 -d "$OUT/kotlin-java" java/src/main/java/com/ricemath/graphinvariants/*.java || return 1
    kotlinc -Werror -jvm-target 22 -cp "$OUT/kotlin-java" -d "$OUT/kotlin-main" kotlin/src/main/kotlin/com/ricemath/graphinvariants/kotlin/*.kt || return 1
    kotlinc -Werror -jvm-target 22 -cp "$OUT/kotlin-java:$OUT/kotlin-main" -d "$OUT/kotlin-test" kotlin/src/test/kotlin/TestMain.kt
}

lint_php() {
    for f in $(files php '*.php'); do php -l "$f" >/dev/null || return 1; done
}

lint_swift() {
    for f in $(files swift '*.swift'); do swiftc -frontend -parse -warnings-as-errors "$f" || return 1; done
}

lint_vb() {
    DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 dotnet format whitespace vb --folder --verify-no-changes
}

case "${1-}" in
    --all | --list) selected=$LANGUAGES ;;
    "") selected=$(changed | cut -d/ -f1 | sort -u) ;;
    *) selected=$* ;;
esac
# At most two language checks run at once, keeping the full check short without excess CPU use.
running=0
for language in $LANGUAGES; do
    [ -d "$language" ] && printf '%s\n' $selected | grep -qx "$language" || continue
    if [ "${1-}" = --list ]; then echo "$language"; continue; fi
    (
        (case "$language" in excel-xll) lint_excel_xll ;; *) lint_"$language" ;; esac) >"$OUT/$language.txt" 2>&1 || { cat "$OUT/$language.txt"; echo "lint: $language has findings"; touch "$OUT/red"; }
        echo "lint: $language is done"
    ) &
    running=$((running + 1))
    if [ "$running" -eq 2 ]; then wait; running=0; fi
done
wait
test ! -e "$OUT/red"
