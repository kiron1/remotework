# remotework

A companion tool for SSH to forward the clipboard from the local machine where
the ssh client runs to the remote machine where the ssh session runs.

This becomes useful for situation where OSC52 cannot be used.

## Setup

The following steps are from the point of view of the machine where we will
execute `ssh example.com`.

1. Copy the shell scripts from `./bin` to the remote machine.
2. Run the `remotework` service process, e.g. `cargo run`
3. When connectin via ssh, we need the option
   `LocalForward remote.sock:remote.sock`. Either put it into your
   [`~/.ssh/config`](https://man.openbsd.org/ssh_config) or use the
   [`-o`](https://man.openbsd.org/ssh#o) or
   [`-L`](https://man.openbsd.org/ssh#L) flag when calling `ssh`.

### Configuring tools

Most tools respect the `BROWSER` environment variable. Export it accordingly to point the the `remoteopen` script.

#### Tmux

For `tmux` see the [`copy-command`](https://man.openbsd.org/tmux#copy-command) option.

```
set -s copy-command 'remotecopy' 
```