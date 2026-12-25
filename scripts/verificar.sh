#!/usr/bin/env bash
# Verificação do projeto: o mesmo comando para quem contribui, para a CI e para assistentes.
# Deteta o que existe no repositório e corre só as verificações que se aplicam
# (Rust com Cargo.toml, JavaScript com package.json, Python com pyproject.toml, Go com go.mod).
#
# Uso: ./scripts/verificar.sh            tudo
#      ./scripts/verificar.sh --rapido   sem os testes (usado pelo .githooks/pre-commit)
# Saída: 0 = tudo certo, 1 = alguma verificação falhou.
# Na CI (CI=true), uma ferramenta em falta conta como falha: o gate não pode passar sem verificar.
#
# Para acrescentar verificações próprias do projeto, edita a secção "Projeto" no fim.

set -uo pipefail
cd "$(git -C "$(dirname "$0")" rev-parse --show-toplevel)" || exit 1

rapido=0
case "${1:-}" in
    --rapido) rapido=1 ;;
    "") ;;
    *) echo "Uso: $0 [--rapido]" >&2; exit 2 ;;
esac

falhas=0
secao() { printf '\n== %s\n' "$1"; }
correr() { # correr <descrição> <comando...>
    if "${@:2}"; then echo "ok: $1"; else echo "FALHOU: $1"; falhas=$((falhas + 1)); fi
}
testes() { # testes <descrição> <comando...>: como correr, mas saltado no modo rápido
    if [ "$rapido" = 1 ]; then echo "saltado: $1 (modo rápido)"; else correr "$@"; fi
}
tem() { command -v "$1" >/dev/null; }
saltar() { # saltar <descrição> <ferramenta>
    if [ "${CI:-}" = true ]; then
        echo "FALHOU: $1 ($2 não instalado na CI)"; falhas=$((falhas + 1))
    else
        echo "saltado: $1 ($2 não instalado)"
    fi
}

mapfile -t ficheiros < <(git ls-files --cached --others --exclude-standard)

secao "Segredos"
padrao='BEGIN [A-Z ]*PRIVATE KEY|gh[pousr]_[A-Za-z0-9]{36}|github_pat_[A-Za-z0-9_]{20,}|sk-ant-[A-Za-z0-9_-]{20,}|sk-[A-Za-z0-9]{32,}|AKIA[0-9A-Z]{16}|xox[baprs]-[A-Za-z0-9-]{10,}'
if tem gitleaks; then
    correr "gitleaks" gitleaks dir --no-banner .
elif [ "${CI:-}" = true ]; then
    saltar "gitleaks" "gitleaks"
else
    # Só os ficheiros que existem: o git ls-files inclui os apagados ainda sem stage.
    # Decide pelo que o grep escreve, não pelo código de saída: o do xargs junta os lotes,
    # e um erro de leitura (saída 2) esconderia um segredo encontrado.
    existentes=()
    for f in "${ficheiros[@]}"; do [ -f "$f" ] && existentes+=("$f"); done
    erros_grep="$(mktemp)"
    achados="$(printf '%s\0' "${existentes[@]}" | xargs -0 -r grep -nIHE "$padrao" -- 2>"$erros_grep")"
    if [ -s "$erros_grep" ]; then
        echo "FALHOU: a procura de segredos não leu todos os ficheiros:"; cat "$erros_grep"; falhas=$((falhas + 1))
    elif [ -n "$achados" ]; then
        printf '%s\n' "$achados"; echo "FALHOU: possível segredo nas linhas acima"; falhas=$((falhas + 1))
    else
        echo "ok: nenhum padrão de segredo conhecido (instala o gitleaks para uma verificação completa)"
    fi
    rm -f "$erros_grep"
fi
sensiveis="$(printf '%s\n' "${ficheiros[@]}" | grep -E '(^|/)(\.env(\.[^/]*)?|[^/]*\.(pem|key|p12|pfx))$' | grep -vE '\.(example|sample|template)$' || true)"
if [ -n "$sensiveis" ]; then
    echo "FALHOU: ficheiros potencialmente sensíveis no repositório:"; echo "$sensiveis"; falhas=$((falhas + 1))
else
    echo "ok: sem ficheiros sensíveis (.env, .pem, .key, .p12, .pfx)"
fi

secao "Fins de linha"
crlf=""
for f in "${ficheiros[@]}"; do [ -f "$f" ] && grep -qI $'\r' "$f" && crlf="$crlf $f"; done
if [ -n "$crlf" ]; then
    echo "FALHOU: ficheiros com CRLF (devem ter LF; ver .gitattributes):$crlf"; falhas=$((falhas + 1))
else
    echo "ok: todos os ficheiros de texto com LF"
fi

mapfile -t scripts_sh < <(printf '%s\n' "${ficheiros[@]}" | grep -E '\.sh$' || true)
if [ "${#scripts_sh[@]}" -gt 0 ]; then
    secao "Shell"
    if tem shellcheck; then correr "shellcheck" shellcheck --severity=warning "${scripts_sh[@]}"
    else saltar "shellcheck" "shellcheck"; fi
fi

if [ -f Cargo.toml ]; then
    secao "Rust"
    # docs/guidelines/test-writing.md: #[ignore] só com referência a issue (#[ignore = "issue #123"])
    ignorados="$(git grep --untracked -nE '#\[ignore' -- '*.rs' | grep -vE 'issue #[0-9]+' || true)"
    if [ -n "$ignorados" ]; then
        echo "FALHOU: #[ignore] sem referência a issue:"; echo "$ignorados"; falhas=$((falhas + 1))
    else
        echo "ok: nenhum #[ignore] sem issue"
    fi
    if tem cargo; then
        correr "cargo fmt" cargo fmt --all --check
        correr "cargo clippy" cargo clippy --all-targets --quiet -- -D warnings
        testes "cargo test" cargo test --workspace --quiet
        if [ -f deny.toml ]; then
            # -L error: os avisos (versões duplicadas) imprimiam a árvore de dependências em cada commit
            if tem cargo-deny; then correr "cargo deny" cargo deny -L error check; else saltar "cargo deny" "cargo-deny"; fi
        fi
        # docs/guidelines/module-boundaries.md: as camadas interiores não dependem de infraestrutura
        if [ -f scripts/camadas.conf ]; then
            interiores="$(sed -n 's/^interiores *= *//p' scripts/camadas.conf)"
            proibidas="$(sed -n 's/^proibidas *= *//p' scripts/camadas.conf)"
            camadas() {
                local c r=0 deps
                for c in $interiores; do
                    if ! deps="$(cargo tree -p "$c" -e normal --prefix none 2>&1)"; then
                        echo "$c: crate não encontrado; ajusta scripts/camadas.conf"; r=1; continue
                    fi
                    if printf '%s\n' "$deps" | grep -E "^($proibidas) "; then echo "^ $c depende de infraestrutura"; r=1; fi
                done
                return $r
            }
            correr "camadas interiores sem infraestrutura (scripts/camadas.conf)" camadas
        fi
    else saltar "Rust" "cargo"; fi
fi

if [ -f package.json ]; then
    secao "JavaScript/TypeScript"
    if ! tem jq; then saltar "scripts do package.json" "jq"
    elif tem npm; then
        for s in lint typecheck test; do
            if jq -e --arg s "$s" '.scripts[$s]' package.json >/dev/null 2>&1; then
                if [ "$s" = test ]; then testes "npm run $s" npm run --silent "$s"
                else correr "npm run $s" npm run --silent "$s"; fi
            fi
        done
    else saltar "npm" "npm"; fi
fi

if [ -f pyproject.toml ] || [ -f requirements.txt ]; then
    secao "Python"
    if tem ruff; then correr "ruff" ruff check .; else saltar "ruff" "ruff"; fi
    if [ -d tests ]; then
        if tem pytest; then testes "pytest" pytest -q; else saltar "pytest" "pytest"; fi
    fi
fi

if [ -f go.mod ]; then
    secao "Go"
    if tem go; then
        gofmt_limpo() { local f; f="$(gofmt -l .)"; [ -z "$f" ] || { echo "por formatar (gofmt -w):"; echo "$f"; return 1; }; }
        correr "gofmt" gofmt_limpo
        correr "go vet" go vet ./...
        testes "go test" go test ./...
    else saltar "Go" "go"; fi
fi

if compgen -G 'docs/guidelines/*.md' >/dev/null; then
    secao "Diretrizes"
    # Padrão (igual à norma), adaptada (declarada em scripts/norma.conf) ou própria do projeto.
    # Só avisa, e só com uma cópia local da norma: nunca falha, nem na CI. A cópia está em HANDBOOK_DIR
    # ou, por omissão, em $PROJECTS_DIR/toolkit/engineering-handbook (PROJECTS_DIR: por omissão, ~/Projects).
    norma="${HANDBOOK_DIR:-${PROJECTS_DIR:-$HOME/Projects}/toolkit/engineering-handbook}/conventions/templates/project/guidelines"
    if [ ! -d "$norma" ]; then
        echo "saltado: comparação com a norma (não há cópia local)"
    else
        adaptadas=" $(sed -n 's/^adaptadas *= *//p' scripts/norma.conf 2>/dev/null | tr '\n' ' ') "
        diferentes=0
        for f in docs/guidelines/*.md; do
            g="${f##*/}"
            [ "$g" = README.md ] && continue
            case "$adaptadas" in *" $g "*) echo "adaptada: $g"; continue ;; esac
            if [ ! -f "$norma/$g" ]; then echo "própria: $g"
            elif ! cmp -s "$f" "$norma/$g"; then
                echo "aviso: $g difere da norma; atualiza-a ou declara-a em scripts/norma.conf"; diferentes=$((diferentes + 1))
            fi
        done
        for g in $adaptadas; do
            [ -f "docs/guidelines/$g" ] || { echo "aviso: $g está em scripts/norma.conf mas não existe em docs/guidelines/"; diferentes=$((diferentes + 1)); }
        done
        [ "$diferentes" -eq 0 ] && echo "ok: diretrizes padrão iguais à norma"
    fi
fi

secao "Projeto"
# Verificações próprias deste projeto (ligações, nomes de ficheiros, etc.). Exemplo:
# correr "ligações" python3 scripts/verificar-ligacoes.py

# docs/guidelines/module-boundaries.md: db, i18n e app não conhecem nenhuma interface
fronteiras() {
    if git grep --untracked -nE '(^|[^A-Za-z0-9_])(egui|egui_extras|eframe|rfd)(::|;| as )|(crate|super)::(\{[^}]*[{ ,])?ui([^A-Za-z0-9_]|$)' -- src/app src/db src/i18n; then
        echo "^ a interface não entra em app, db nem i18n"; return 1
    fi
}
correr "app, db e i18n sem interface" fronteiras

echo
if [ "$falhas" -eq 0 ]; then echo "Tudo certo."; else echo "$falhas verificação(ões) falharam."; exit 1; fi
