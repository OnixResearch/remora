# Scheduled review systemd timer example

This example wraps the same bounded scheduled-review loop as the cron example with a oneshot unit and timer. It is safe to copy for local validation when paired with the dry-run sample config below.

## Unit

```ini
[Unit]
Description=Run Remora scheduled review loop
Documentation=file:/usr/share/doc/remora/review-schedule-cron.md

[Service]
Type=oneshot
User=remora
Group=remora
Environment=REMORA_CONFIG=/etc/remora/review-schedule-dry-run.json
Environment=REMORA_STATE_DIR=/var/lib/remora/review-schedule
ExecStart=/usr/bin/remora review-schedule --config ${REMORA_CONFIG} --state-dir ${REMORA_STATE_DIR} --dry-run
ExecStartPost=/usr/bin/remora review-schedule summarize --state-dir ${REMORA_STATE_DIR} --format text --config ${REMORA_CONFIG}
ExecStartPost=/usr/bin/remora review-schedule status --state-dir ${REMORA_STATE_DIR} --format text --config ${REMORA_CONFIG} --fail-on failed,provider_failure,child_review_failure,pre_run_failure
StateDirectory=remora/review-schedule
NoNewPrivileges=true
PrivateTmp=true
ProtectSystem=strict
ProtectHome=true
ReadWritePaths=/var/lib/remora/review-schedule
```

## Timer

```ini
[Unit]
Description=Run Remora scheduled reviews every morning

[Timer]
OnCalendar=*-*-* 07:15:00
Persistent=true
RandomizedDelaySec=15m
Unit=remora-review-schedule.service

[Install]
WantedBy=timers.target
```

## Operator checks

Install the unit with `--dry-run` first. A dry-run invocation MUST NOT resolve provider tokens or mutate providers. It should still write root evidence under `REMORA_STATE_DIR`:

- `review-schedule-report.json`
- `review-schedule-rollup.json`
- `review-schedule-index.json`
- `review-schedule-last-status.json` after `status`
- `review-schedule-pre-run-failure.json` if setup fails before normal artifacts exist

Use `journalctl -u remora-review-schedule.service` only to find the state directory or command stderr. Dashboards and alerts should read `review-schedule status --format json`, `review-schedule summarize`, or the root JSON artifacts rather than parsing logs.
