/**
 * Built-in knowledge of common commands for the ghost-text auto-complete:
 * their subcommands, common flags, and what kind of argument they take.
 * Lists are ordered most-used first — when several entries match what's
 * typed, the first one is suggested.
 */

/** What a command's plain arguments are: files, folders only, ssh hosts,
 * or nothing Glyph can complete. */
export type ArgKind = "path" | "dir" | "host" | "none";

export type CommandSpec = {
  subcommands?: Record<string, CommandSpec>;
  flags?: string[];
  args?: ArgKind;
};

const path: CommandSpec = { args: "path" };
const none: CommandSpec = { args: "none" };

const npmLike = (extra: Record<string, CommandSpec> = {}): CommandSpec => ({
  subcommands: {
    run: none,
    install: { flags: ["--save-dev", "--global", "--force"] },
    test: none,
    start: none,
    build: none,
    ci: none,
    uninstall: none,
    update: none,
    outdated: none,
    publish: none,
    init: none,
    exec: none,
    list: none,
    audit: none,
    ...extra,
  },
  flags: ["--version", "--help"],
});

const git: CommandSpec = {
  subcommands: {
    status: { flags: ["--short", "--branch"] },
    add: { args: "path", flags: ["--all", "--patch", "--update"] },
    commit: { flags: ["--message", "--amend", "--all", "--no-edit", "--no-verify"] },
    checkout: { args: "path", flags: ["-b"] },
    switch: { flags: ["--create", "--detach"] },
    push: { flags: ["--force-with-lease", "--set-upstream", "--tags", "--force"] },
    pull: { flags: ["--rebase", "--ff-only"] },
    fetch: { flags: ["--all", "--prune", "--tags"] },
    branch: { flags: ["--delete", "--all", "--remotes", "--move", "--show-current"] },
    log: { flags: ["--oneline", "--graph", "--all", "--stat", "--decorate"] },
    diff: { args: "path", flags: ["--staged", "--cached", "--stat", "--name-only"] },
    merge: { flags: ["--no-ff", "--abort", "--squash"] },
    rebase: { flags: ["--interactive", "--continue", "--abort", "--onto"] },
    restore: { args: "path", flags: ["--staged", "--source"] },
    reset: { args: "path", flags: ["--hard", "--soft", "--mixed"] },
    stash: { subcommands: { pop: none, list: none, apply: none, drop: none, show: none, push: none, clear: none } },
    clone: { flags: ["--depth", "--branch", "--recursive"] },
    remote: { subcommands: { add: none, remove: none, "set-url": none, "get-url": none, rename: none, show: none } },
    tag: { flags: ["--annotate", "--delete", "--list"] },
    "cherry-pick": { flags: ["--continue", "--abort"] },
    show: none,
    rm: { args: "path", flags: ["--cached", "-r"] },
    mv: path,
    init: none,
    revert: none,
    blame: path,
    worktree: { subcommands: { add: { args: "dir" }, list: none, remove: none, prune: none } },
    config: { flags: ["--global", "--list", "--local", "--unset"] },
    bisect: { subcommands: { start: none, good: none, bad: none, reset: none } },
    submodule: { subcommands: { update: { flags: ["--init", "--recursive"] }, add: none, status: none } },
    clean: { flags: ["-fd", "--dry-run"] },
    reflog: none,
  },
  flags: ["--version", "--help"],
};

const dockerContainerCmds: Record<string, CommandSpec> = {
  ps: { flags: ["--all", "--quiet"] },
  run: { flags: ["--rm", "--interactive", "--tty", "--detach", "--name", "--publish", "--volume", "--env"] },
  exec: { flags: ["--interactive", "--tty"] },
  build: { args: "dir", flags: ["--tag", "--file", "--no-cache"] },
  images: none,
  pull: none,
  push: none,
  logs: { flags: ["--follow", "--tail"] },
  stop: none,
  start: none,
  restart: none,
  rm: { flags: ["--force"] },
  rmi: none,
  inspect: none,
  login: none,
  tag: none,
};

const docker: CommandSpec = {
  subcommands: {
    ...dockerContainerCmds,
    compose: {
      subcommands: {
        up: { flags: ["--detach", "--build", "--force-recreate"] },
        down: { flags: ["--volumes", "--remove-orphans"] },
        ps: none,
        logs: { flags: ["--follow", "--tail"] },
        build: { flags: ["--no-cache"] },
        exec: none,
        restart: none,
        pull: none,
        run: { flags: ["--rm"] },
        stop: none,
      },
    },
    system: { subcommands: { prune: { flags: ["--all", "--volumes"] }, df: none } },
    volume: { subcommands: { ls: none, rm: none, prune: none, create: none, inspect: none } },
    network: { subcommands: { ls: none, rm: none, create: none, inspect: none, prune: none } },
  },
  flags: ["--version", "--help"],
};

const cargo: CommandSpec = {
  subcommands: {
    build: { flags: ["--release", "--all-targets", "--workspace"] },
    run: { flags: ["--release", "--example", "--bin"] },
    test: { flags: ["--release", "--workspace", "--lib", "--", "--nocapture"] },
    check: { flags: ["--all-targets", "--workspace"] },
    clippy: { flags: ["--all-targets", "--", "-D", "warnings"] },
    fmt: { flags: ["--check", "--all"] },
    add: { flags: ["--dev", "--features"] },
    remove: none,
    update: none,
    new: { args: "dir", flags: ["--lib", "--bin"] },
    init: none,
    doc: { flags: ["--open", "--no-deps"] },
    install: { flags: ["--path", "--locked"] },
    bench: none,
    clean: none,
    publish: none,
    tree: none,
  },
  flags: ["--version", "--help"],
};

const systemctl: CommandSpec = {
  subcommands: {
    status: none,
    start: none,
    stop: none,
    restart: none,
    reload: none,
    enable: { flags: ["--now"] },
    disable: { flags: ["--now"] },
    "daemon-reload": none,
    "list-units": { flags: ["--failed", "--type"] },
    "is-active": none,
    "is-enabled": none,
    mask: none,
    unmask: none,
  },
  flags: ["--user", "--now", "--no-pager"],
};

const apt: CommandSpec = {
  subcommands: {
    install: { flags: ["-y", "--no-install-recommends"] },
    update: none,
    upgrade: { flags: ["-y"] },
    remove: { flags: ["-y", "--purge"] },
    search: none,
    show: none,
    autoremove: { flags: ["-y"] },
    purge: none,
    list: { flags: ["--installed", "--upgradable"] },
    "full-upgrade": none,
  },
};

const kubectl: CommandSpec = {
  subcommands: {
    get: { subcommands: { pods: none, services: none, deployments: none, nodes: none, namespaces: none, ingress: none, configmaps: none, secrets: none, all: none } },
    describe: { subcommands: { pod: none, service: none, deployment: none, node: none } },
    logs: { flags: ["--follow", "--tail", "--previous", "--container"] },
    apply: { flags: ["--filename", "-f"] },
    delete: { flags: ["--filename", "-f"] },
    exec: { flags: ["--stdin", "--tty", "-it"] },
    "port-forward": none,
    config: { subcommands: { "get-contexts": none, "use-context": none, "current-context": none, view: none } },
    rollout: { subcommands: { status: none, restart: none, undo: none, history: none } },
    scale: none,
    edit: none,
    create: none,
    top: { subcommands: { pods: none, nodes: none } },
  },
  flags: ["--namespace", "--all-namespaces", "--output", "--context"],
};

export const COMMAND_SPECS: Record<string, CommandSpec> = {
  git,
  npm: npmLike(),
  pnpm: npmLike({ add: { flags: ["--save-dev", "--global"] }, dev: none, dlx: none, remove: none }),
  yarn: npmLike({ add: { flags: ["--dev"] }, dev: none, remove: none }),
  cargo,
  docker,
  podman: { subcommands: dockerContainerCmds },
  "docker-compose": docker.subcommands!.compose,
  systemctl,
  journalctl: { flags: ["--follow", "--unit", "--since", "--boot", "--no-pager", "--user"] },
  apt,
  "apt-get": apt,
  kubectl,
  make: none,
  ssh: { args: "host", flags: ["-p", "-i", "-L", "-N"] },
  scp: { args: "host", flags: ["-r", "-P", "-i"] },
  rsync: { args: "path", flags: ["-avz", "--delete", "--progress", "--dry-run", "--exclude"] },
  cd: { args: "dir" },
  pushd: { args: "dir" },
  mkdir: { args: "dir", flags: ["-p"] },
  rmdir: { args: "dir" },
  ls: { args: "path", flags: ["-la", "-lh", "-a", "-l"] },
  cat: path,
  less: path,
  head: { args: "path", flags: ["-n"] },
  tail: { args: "path", flags: ["-f", "-n"] },
  vim: path,
  nvim: path,
  vi: path,
  nano: path,
  code: path,
  rm: { args: "path", flags: ["-rf", "-r", "-i"] },
  cp: { args: "path", flags: ["-r", "-a"] },
  mv: path,
  touch: path,
  chmod: { args: "path", flags: ["+x", "-R"] },
  chown: { args: "path", flags: ["-R"] },
  source: path,
  bash: path,
  sh: path,
  python: path,
  python3: path,
  node: path,
  tar: { args: "path", flags: ["-xzf", "-czf", "-xf", "-tf", "-xJf"] },
  unzip: path,
  grep: { args: "path", flags: ["-rn", "-i", "-r", "-n", "-v", "-l", "--color=auto"] },
  find: { args: "dir", flags: ["-name", "-type", "-iname", "-maxdepth", "-exec", "-delete"] },
  du: { args: "path", flags: ["-sh", "-h"] },
  df: { flags: ["-h"] },
  diff: { args: "path", flags: ["-u", "-r"] },
  wc: { args: "path", flags: ["-l"] },
  file: path,
  open: path,
  "xdg-open": path,
};

/** Common commands with no spec of their own, for completing the first
 * word. History is checked before this list, so the user's own commands
 * still come first. */
const EXTRA_COMMANDS = [
  "clear",
  "exit",
  "echo",
  "export",
  "sudo",
  "man",
  "htop",
  "top",
  "ps",
  "kill",
  "killall",
  "pkill",
  "which",
  "whoami",
  "history",
  "curl",
  "wget",
  "ping",
  "free",
  "uname",
  "env",
  "alias",
  "zip",
  "sed",
  "awk",
  "sort",
  "uniq",
  "xargs",
  "tee",
  "watch",
  "tmux",
  "screen",
  "go",
  "rustup",
  "pip",
  "pip3",
  "npx",
  "bun",
  "deno",
  "gh",
  "ln",
  "lsof",
  "ip",
  "nmcli",
  "reboot",
  "shutdown",
];

export const COMMAND_NAMES: string[] = [...Object.keys(COMMAND_SPECS), ...EXTRA_COMMANDS];
