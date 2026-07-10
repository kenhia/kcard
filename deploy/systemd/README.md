# kcard systemd units

User-level units for running ancillary kcard tasks on a Linux host.

## Daily backup

Installs a once-a-day Postgres dump into `/gratch/kcard-Backup/`
(override via `KCARD_BACKUP_DIR`), pruning files older than 30 days
while always keeping the most recent 7.

Prereqs:

- kcard stack is running locally (`deploy/compose.yml`).
- User lingering enabled so timers fire when logged out:
  `sudo loginctl enable-linger "$USER"`.

Install:

```sh
mkdir -p ~/.config/systemd/user
cp deploy/systemd/kcard-backup.service ~/.config/systemd/user/
cp deploy/systemd/kcard-backup.timer   ~/.config/systemd/user/
systemctl --user daemon-reload
systemctl --user enable --now kcard-backup.timer
```

Verify:

```sh
systemctl --user list-timers kcard-backup.timer
systemctl --user start kcard-backup.service    # run once now
journalctl --user -u kcard-backup.service -n 50
ls -la /gratch/kcard-Backup/
```

Uninstall:

```sh
systemctl --user disable --now kcard-backup.timer
rm ~/.config/systemd/user/kcard-backup.{service,timer}
systemctl --user daemon-reload
```
