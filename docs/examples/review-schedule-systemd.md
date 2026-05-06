# Scheduled review systemd timer example

This example wraps the same bounded scheduled-review loop as the cron example with a oneshot unit and timer. It is safe to copy for local validation when paired with the dry-run sample config below.

## Unit

```ini
[Unit]
Description=Run Changebot scheduled review loop
Documentation=file:/usr/share/doc/changebot/review-schedule-cron.md

[Service]
Type=oneshot
User=changebot
Group=changebot
Environment=CHANGEBOT_CONFIG=/etc/changebot/review-schedule-dry-run.json
Environment=CHANGEBOT_STATE_DIR=/var/lib/changebot/review-schedule
ExecStart=/usr/bin/changebot review-schedule --config ${CHANGEBOT_CONFIG} --state-dir ${CHANGEBOT_STATE_DIR} --dry-run
ExecStartPost=/usr/bin/changebot review-schedule summarize --state-dir ${CHANGEBOT_STATE_DIR} --format text --config ${CHANGEBOT_CONFIG}
ExecStartPost=/usr/bin/changebot review-schedule status --state-dir ${CHANGEBOT_STATE_DIR} --format text --config ${CHANGEBOT_CONFIG} --fail-on failed,provider_failure,child_review_failure,pre_run_failure
StateDirectory=changebot/review-schedule
NoNewPrivileges=true
PrivateTmp=true
ProtectSystem=strict
ProtectHome=true
ReadWritePaths=/var/lib/changebot/review-schedule
```

## Timer

```ini
[Unit]
Description=Run Changebot scheduled reviews every morning

[Timer]
OnCalendar=*-*-* 07:15:00
Persistent=true
RandomizedDelaySec=15m
Unit=changebot-review-schedule.service

[Install]
WantedBy=timers.target
```

## Operator checks

Install the unit with `--dry-run` first. A dry-run invocation MUST NOT resolve provider tokens or mutate providers. It should still write root evidence under `CHANGEBOT_STATE_DIR`:

- `review-schedule-report.json`
- `review-schedule-rollup.json`
- `review-schedule-index.json`
- `review-schedule-last-status.json` after `status`
- `review-schedule-pre-run-failure.json` if setup fails before normal artifacts exist

Use `journalctl -u changebot-review-schedule.service` only to find the state directory or command stderr. Dashboards and alerts should read `review-schedule status --format json`, `review-schedule summarize`, or the root JSON artifacts rather than parsing logs.
