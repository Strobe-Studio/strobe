//! strobe completions: a script for Tab in the shell. All words and options in it come from the list of commands, and the
//! scenes from strobe files when Tab is pressed, so nothing stands here twice.
use crate::shell::{self, options};
use crate::tools::TOOLS;
use crate::words::WORDS;
use serde_json::Value;

pub const SHELLS: [&str; 4] = ["bash", "zsh", "fish", "powershell"];

pub const MORE: &str = "It writes into no file. Put one line into the file that your shell reads at its start:
  bash, ~/.bashrc                      source <(strobe completions bash)
  zsh, ~/.zshrc, after compinit        source <(strobe completions zsh)
  fish, ~/.config/fish/config.fish     strobe completions fish | source
  PowerShell, the file in $PROFILE     strobe completions powershell | Out-String | Invoke-Expression";

/// What can follow a command.
struct Line {
    name: &'static str,
    about: &'static str,
    /// Its options, and those of them that need something after them, with what that may be when it is one of a few.
    options: Vec<String>,
    values: Vec<(String, Vec<String>)>,
    /// What its first word may be.
    first: Vec<String>,
    /// Whether it wants a scene.
    scenes: bool,
}

const COMMON: [&str; 4] = ["--json", "--project", "--help", "--version"];

fn few(field: &Value) -> Vec<String> { field["enum"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect() }

fn lines() -> Vec<Line> {
    let tools = TOOLS.iter().map(|t| {
        let schema = (t.input)();
        let options = options(t, &schema);
        let field = |option: &str| schema["properties"].get(option.trim_start_matches('-')).cloned();
        // Those that may stand without their name can be typed with it too.
        let mut named = options.clone();
        named.extend(t.args.iter().map(|a| format!("--{a}")).filter(|a| !options.contains(a)));
        let values = named.iter().filter(|o| *o != "--json" && field(o).is_none_or(|f| f["type"] != "boolean")).map(|o| (o.clone(), field(o).map(|f| few(&f)).unwrap_or_default())).collect();
        Line { name: t.name, about: t.about, values, first: t.args.first().map(|a| few(&schema["properties"][*a])).unwrap_or_default(), scenes: t.args.contains(&"path"), options }
    });
    let words = WORDS.iter().map(|w| {
        let mut options: Vec<String> = w.options.iter().map(|o| o.0.to_owned()).collect();
        let mut values: Vec<(String, Vec<String>)> = w.options.iter().filter(|o| !o.1.is_empty()).map(|o| (o.0.to_owned(), vec![])).collect();
        if !options.iter().any(|o| o == "--json") { options.push("--json".into()); }
        if w.folder { options.push("--project".into()); values.push(("--project".into(), vec![])); }
        let first = match w.name { "help" => shell::all().map(|c| c.0.to_owned()).collect(), "do" => TOOLS.iter().map(|t| t.name.to_owned()).collect(), "completions" => SHELLS.map(str::to_owned).to_vec(), _ => vec![] };
        Line { name: w.name, about: w.about, options, values, first, scenes: w.usage.starts_with("<scene>") }
    });
    tools.chain(words).collect()
}

/// The script for a shell, or nothing when there is none.
pub fn script(shell: &str) -> Option<String> {
    let all = lines();
    Some(match shell { "bash" => bash(&all), "zsh" => zsh(&all), "fish" => fish(&all), "powershell" => powershell(&all), _ => return None })
}

fn names(all: &[Line]) -> String { all.iter().map(|l| l.name).collect::<Vec<_>>().join(" ") }

/// Which command it is, for bash and zsh: the first word that is no option. Then the lists as the arms of a case.
fn arms(all: &[Line]) -> (String, String) {
    let mut values = String::new();
    // Options with the same words after them stand together. Those with none leave it to the shell, which knows files.
    let free: Vec<String> = all.iter().flat_map(|l| l.values.iter().filter(|v| v.1.is_empty()).map(|v| format!("'{} {}'", l.name, v.0))).collect();
    for l in all { for (option, of) in l.values.iter().filter(|v| !v.1.is_empty()) { values += &format!("    '{} {option}') list='{}' ;;\n", l.name, of.join(" ")); } }
    values += &format!("    *' --project'|{}) return ;;\n", free.join("|"));
    let mut commands = format!("    '') list='{} {}' ;;\n", names(all), COMMON.join(" "));
    for l in all { commands += &format!("    {}) list='{}'; first='{}'{} ;;\n", l.name, l.options.join(" "), l.first.join(" "), if l.scenes { "; scenes=1" } else { "" }); }
    (values, commands)
}

fn bash(all: &[Line]) -> String {
    let (values, commands) = arms(all);
    format!(r#"# Tab for strobe in bash. Made by: strobe completions bash
_strobe() {{
  local word=${{COMP_WORDS[COMP_CWORD]}} before=${{COMP_WORDS[COMP_CWORD-1]}} command='' project=() at=0 i list='' first='' scenes='' path typed
  COMPREPLY=()
  for ((i = 1; i < COMP_CWORD; i++)); do
    case ${{COMP_WORDS[i]}} in
      --project) typed=${{COMP_WORDS[i+1]//[\\\"\']/}}; project=(--project "${{typed/#\~\//$HOME/}}"); i=$((i + 1)) ;;
      -*) ;;
      *) if [ -z "$command" ]; then command=${{COMP_WORDS[i]}}; at=$i; fi ;;
    esac
  done
  case "$command $before" in
{values}    *)
      case $command in
{commands}      esac
      if [ "$at" -gt 0 ] && [ "$COMP_CWORD" -eq $((at + 1)) ]; then list="$list $first"; fi ;;
  esac
  COMPREPLY=($(compgen -W "$list" -- "$word"))
  if [ -n "$scenes" ] && [[ $word != -* ]]; then
    # As it is without quotes and backslashes.
    typed=${{word//[\\\"\']/}}
    while IFS= read -r path; do
      if [[ $path == "$typed"* && $path == *.scene.* ]]; then COMPREPLY+=("$(printf %q "$path")"); fi
    done < <("${{COMP_WORDS[0]}}" files --kind scene --all "${{project[@]}}" 2>/dev/null)
  fi
}}
complete -o default -F _strobe strobe
"#)
}

fn zsh(all: &[Line]) -> String {
    let (values, commands) = arms(all);
    let about: String = all.iter().map(|l| format!("    {}\n", quoted(&format!("{}:{}", l.name, l.about), r"'\''"))).collect();
    format!(r#"#compdef strobe
# Tab for strobe in zsh. Made by: strobe completions zsh
_strobe() {{
  local command='' at=0 i list='' first='' scenes='' before=$words[CURRENT-1]
  local -a project commands found
  commands=(
{about}  )
  for ((i = 2; i < CURRENT; i++)); do
    case $words[i] in
      --project) project=(--project "${{(Q)words[i+1]}}"); i=$((i + 1)) ;;
      -*) ;;
      *) if [[ -z $command ]]; then command=$words[i]; at=$i; fi ;;
    esac
  done
  case "$command $before" in
{values}    *)
      case $command in
{commands}      esac
      if (( at > 0 && CURRENT == at + 1 )); then list="$list $first"; fi ;;
  esac
  if [[ -z $command && $PREFIX != -* && $before != --project ]]; then _describe command commands; return; fi
  if [[ -n $scenes && $PREFIX != -* ]]; then
    found=(${{(f)"$($words[1] files --kind scene --all $project 2>/dev/null)"}})
    compadd -- ${{(M)found:#*.scene.*}}
  fi
  compadd -- ${{=list}}
  [[ $PREFIX == -* || -n $first ]] || _files
}}
if [[ $funcstack[1] == _strobe ]]; then _strobe "$@"; else compdef _strobe strobe; fi
"#).replace(") return ;;\n", ") _files; return ;;\n")
}

/// A text in single quotes, with this in the place of one inside it.
fn quoted(text: &str, quote: &str) -> String { format!("'{}'", text.replace('\'', quote)) }

fn fish(all: &[Line]) -> String {
    let text = |t: &str| quoted(&t.replace('\\', r"\\"), r"\'");
    let mut out = String::from(r#"# Tab for strobe in fish. Made by: strobe completions fish
# The first word that is no option, and how many words follow it.
function __strobe_command
    set -l words (commandline -opc)
    set -l skip 0
    set -l command
    for word in $words[2..-1]
        if test $skip = 1
            set skip 0
        else if test "$word" = --project
            set skip 1
        else if set -q command[1]
            set -a command $word
        else if not string match -q -- '-*' $word
            set command $word
        end
    end
    printf '%s\n' $command
end
function __strobe_in
    set -l words (__strobe_command)
    test "$words[1]" = "$argv[1]"
end
function __strobe_first
    set -l words (__strobe_command)
    test (count $words) = 1; and test "$words[1]" = "$argv[1]"
end
function __strobe_none
    test -z "$(__strobe_command)"
end
function __strobe_scenes
    set -l words (commandline -opc)
    set -l project
    if set -l at (contains -i -- --project $words)
        set project --project $words[(math $at + 1)]
    end
    $words[1] files --kind scene --all $project 2>/dev/null | string match -- '*.scene.*'
end
complete -c strobe -l json -d 'The answer as JSON.'
complete -c strobe -l project -r -d 'The project, when you are not in its folder.'
"#);
    for l in all {
        out += &format!("complete -c strobe -n __strobe_none -f -a {} -d {}\n", l.name, text(l.about));
        for o in l.options.iter().filter(|o| !COMMON.contains(&o.as_str())) {
            let values = l.values.iter().find(|v| v.0 == *o).map(|v| if v.1.is_empty() { " -r".into() } else { format!(" -x -a {}", text(&v.1.join(" "))) }).unwrap_or_default();
            out += &format!("complete -c strobe -n '__strobe_in {}' -l {}{values}\n", l.name, o.trim_start_matches('-'));
        }
        if !l.first.is_empty() { out += &format!("complete -c strobe -n '__strobe_first {}' -f -a {}\n", l.name, text(&l.first.join(" "))); }
        if l.scenes { out += &format!("complete -c strobe -n '__strobe_in {}' -a '(__strobe_scenes)'\n", l.name); }
    }
    out
}

fn powershell(all: &[Line]) -> String {
    let list = |of: &[String]| format!("@({})", of.iter().map(|w| quoted(w, "''")).collect::<Vec<_>>().join(", "));
    let rows: String = all.iter().map(|l| {
        let values: String = l.values.iter().map(|(o, of)| format!("{} = {}; ", quoted(o, "''"), list(of))).collect();
        format!("    {} = @{{ about = {}; options = {}; values = @{{ {values}}}; first = {}; scenes = ${} }}\n", quoted(l.name, "''"), quoted(l.about, "''"), list(&l.options), list(&l.first), l.scenes)
    }).collect();
    format!(r#"# Tab for strobe in PowerShell. Made by: strobe completions powershell
Register-ArgumentCompleter -Native -CommandName strobe -ScriptBlock {{
  param($word, $line, $cursor)
  $all = [ordered]@{{
{rows}  }}
  $words = @($line.CommandElements | Where-Object {{ $_.Extent.EndOffset -lt $cursor }} | ForEach-Object {{ "$_" }})
  $command = ''; $project = @(); $at = 0
  for ($i = 1; $i -lt $words.Count; $i++) {{
    if ($words[$i] -eq '--project') {{ if ($i + 1 -lt $words.Count) {{ $project = @('--project', $words[$i + 1].Trim('"', "'")) }}; $i++ }}
    elseif (-not $words[$i].StartsWith('-') -and -not $command) {{ $command = $words[$i]; $at = $i }}
  }}
  $before = $words[$words.Count - 1]
  if ($before -eq '--project') {{ return }}
  $found = @()
  if (-not $command) {{ $found = @($all.Keys) + {common} }}
  elseif ($all.Contains($command)) {{
    $c = $all[$command]
    if ($c.values.ContainsKey($before)) {{ $found = $c.values[$before] }}
    else {{
      $found = @($c.options)
      if ($words.Count -eq $at + 1) {{ $found += $c.first }}
      if ($c.scenes) {{ $found += @(& $words[0] files --kind scene --all @project 2>$null | Where-Object {{ $_ -like '*.scene.*' }}) }}
    }}
  }}
  $found | Where-Object {{ $_ -and "$_".StartsWith($word) }} | ForEach-Object {{
    $about = if (-not $command -and $all.Contains($_)) {{ $all[$_].about }} else {{ $_ }}
    $text = if ($_ -match "[\s']") {{ "'" + $_.Replace("'", "''") + "'" }} else {{ $_ }}
    [System.Management.Automation.CompletionResult]::new($text, $_, 'ParameterValue', $about)
  }}
}}
"#, common = list(&COMMON.map(str::to_owned)))
}
