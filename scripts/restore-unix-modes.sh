#!/usr/bin/env bash
set -euo pipefail

if ! repo_root=$(git rev-parse --show-toplevel); then
    printf 'Erro: executa este script dentro de um repositório Git restaurado.\n' >&2
    exit 1
fi

cd "$repo_root"
updated=0

while IFS= read -r -d '' entry; do
    metadata=${entry%%$'\t'*}
    path=${entry#*$'\t'}
    mode=${metadata%% *}

    case "$mode" in
        100755)
            chmod +x "$repo_root/$path"
            updated=$((updated + 1))
            ;;
        100644)
            chmod -x "$repo_root/$path"
            ;;
    esac
done < <(git ls-files --stage -z)

# Os .sh não versionados (por exemplo, em .tmp/) não têm modo no índice.
while IFS= read -r -d '' path; do
    chmod +x "$repo_root/$path"
    updated=$((updated + 1))
done < <(git ls-files --others -z -- '*.sh')

printf 'Modos executáveis restaurados para %s ficheiro(s).\n' "$updated"
