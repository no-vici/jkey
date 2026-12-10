pub fn init_zsh(cmd: &str) -> String {
    format!(
        r#"# jkey shell integration for Zsh
__jkey_pwd() {{
    \builtin pwd -L
}}

__jkey_cd() {{
    \builtin cd -- "$@"
}}

__jkey_hook() {{
    \command jkey add -- "$(__jkey_pwd)" >/dev/null 2>&1 &!
}}

\builtin typeset -ga chpwd_functions
chpwd_functions=("${{(@)chpwd_functions:#__jkey_hook}}")
chpwd_functions+=(__jkey_hook)

__jkey_j() {{
    if [[ "$#" -eq 0 ]]; then
        __jkey_cd ~
    elif [[ "$#" -eq 1 ]] && [[ "$1" = '-' ]]; then
        __jkey_cd "${{OLDPWD}}"
    elif [[ "$#" -eq 1 ]] && {{ [[ "$1" =~ ^[-+][0-9]+$ ]] || (\builtin cd -q -- "$1") &>/dev/null; }}; then
        __jkey_cd "$1"
    elif [[ "$#" -eq 2 ]] && [[ "$1" = "--" ]]; then
        __jkey_cd "$2"
    else
        \builtin local result
        result="$(\command jkey query --exclude "$(__jkey_pwd)" -- "$@")" && __jkey_cd "${{result}}"
    fi
}}

__jkey_ji() {{
    \builtin local result
    result="$(\command jkey query --interactive -- "$@")" && __jkey_cd "${{result}}"
}}

function {cmd}() {{
    __jkey_j "$@"
}}

function {cmd}i() {{
    __jkey_ji "$@"
}}
"#,
        cmd = cmd
    )
}

pub fn init_fish(cmd: &str) -> String {
    format!(
        r#"# jkey shell integration for Fish
function __jkey_pwd
    builtin pwd -L
end

function __jkey_cd
    builtin cd $argv
end

function __jkey_hook --on-variable PWD
    command jkey add -- (__jkey_pwd) >/dev/null 2>&1 &
end

function __jkey_j
    set -l argc (count $argv)
    if test $argc -eq 0
        __jkey_cd ~
    else if test $argc -eq 1 -a "$argv[1]" = "-"
        __jkey_cd $OLDPWD
    else if test $argc -eq 1 -a -d "$argv[1]"
        __jkey_cd "$argv[1]"
    else
        set -l result (command jkey query --exclude (__jkey_pwd) -- $argv)
        and __jkey_cd "$result"
    end
end

function __jkey_ji
    set -l result (command jkey query --interactive -- $argv)
    and __jkey_cd "$result"
end

function {cmd}
    __jkey_j $argv
end

function {cmd}i
    __jkey_ji $argv
end
"#,
        cmd = cmd
    )
}
