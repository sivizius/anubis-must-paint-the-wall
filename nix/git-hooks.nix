# Pre-commit hooks, managed by git-hooks.nix. `nix develop` installs them into
# .git/hooks; `nix flake check` runs them on the whole repository.
{ lib, pkgs }:

let
  # `node --check` only checks its first argument, so check one file at a time.
  nodeCheck = pkgs.writeShellScript "node-check" ''
    status=0
    for file in "$@"; do
      ${lib.getExe pkgs.nodejs} --check "$file" || status=1
    done
    exit $status
  '';

  # gitleaks needs git to read the staged changes.
  gitleaks = pkgs.writeShellScript "gitleaks-staged" ''
    export PATH=${lib.makeBinPath [ pkgs.git ]}:$PATH
    exec ${lib.getExe pkgs.gitleaks} git --pre-commit --staged --redact --no-banner --verbose
  '';

  # typos, with British spellings (colour, licence, behaviour, …) as the norm.
  britishTypos = "${lib.getExe pkgs.typos} --config ${typosConfig}";
  typosConfig = pkgs.writeText "typos.toml" ''
    [default]
    locale = "en-gb"
    # `inline code` keeps the spelling of the code it quotes.
    extend-ignore-re = ["`[^`\n]*`"]
  '';
in
{
  # Syntax checks
  node-check = {
    enable = true;
    name = "node --check";
    entry = "${nodeCheck}";
    files = "\\.(js|mjs)$";
  };
  check-json.enable = true;
  check-yaml.enable = true;
  check-merge-conflicts.enable = true;

  # Linting
  biome.enable = true; # JavaScript, CSS and JSON; configured in biome.json
  actionlint.enable = true; # GitHub Actions workflows
  markdownlint = {
    enable = true;
    settings.configuration = {
      MD013 = {
        line_length = 120;
        tables = false;
        code_blocks = false;
      };
      MD033 = false; # inline HTML
      MD041 = false; # templates and snippets may start without a top-level heading
    };
  };
  nixfmt.enable = true;
  deadnix.enable = true;
  statix.enable = true;
  editorconfig-checker = {
    enable = true;
    excludes = [ "^LICENSE$" ]; # the official licence text, kept verbatim
  };

  # British English in prose and commit messages. Code is not checked, as web
  # APIs use American spellings (`color`, `center`).
  british-english = {
    enable = true;
    name = "British English (typos)";
    entry = britishTypos;
    files = "(\\.md$|^\\.github/ISSUE_TEMPLATE/)";
    excludes = [ "^LICENSE$" ];
  };
  british-english-commit-message = {
    enable = true;
    name = "British English in the commit message (typos)";
    entry = britishTypos;
    stages = [ "commit-msg" ];
  };

  # Hygiene
  end-of-file-fixer.enable = true;
  trim-trailing-whitespace.enable = true;
  mixed-line-endings.enable = true;
  check-executables-have-shebangs.enable = true;
  check-shebang-scripts-are-executable.enable = true;
  check-added-large-files = {
    enable = true;
    # The gameplay GIF in docs/ is a few MB.
    args = [ "--maxkb=5000" ];
  };

  # Secrets
  gitleaks = {
    enable = true;
    entry = "${gitleaks}";
    pass_filenames = false;
  };
}
