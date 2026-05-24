# kcard topology (b): ansible-k driven deployment

This deployment joins the existing `kubsdb` docker network so kcard can
reach the shared `kubsdb-net` Postgres cluster managed elsewhere. It is
the recommended layout for the homelab (`gratch` notes refer to
`ansible-k` as the canonical control plane).

## Contracts

| Item            | Value                                              |
| --------------- | -------------------------------------------------- |
| Image           | `ghcr.io/<org>/kcard:vX.Y.Z` (always pin a tag)   |
| Network         | external: `kubsdb-net`                             |
| Database        | shared Postgres at `kubsdb.kubsdb-net:5432`        |
| Vault secret    | `vault_kcard_db_url` (full `DATABASE_URL`)         |
| Log path        | host `/datastore/kcard/` mounted at `/var/log`     |
| Reverse proxy   | upstream from your existing nginx / Caddy server   |

## Pre-start migration

`kcard-api` runs `sqlx::migrate!` on boot, but for ansible-k flows we run
a one-shot migration container first so a failed migration aborts the
play instead of crash-looping the long-running service:

```yaml
- name: kcard | run pre-start migrations
  community.docker.docker_container:
    name: kcard-migrate
    image: "ghcr.io/{{ kcard_image_org }}/kcard:{{ kcard_image_tag }}"
    networks:
      - name: kubsdb-net
    env:
      DATABASE_URL: "{{ vault_kcard_db_url }}"
    command: ["/usr/local/bin/kcard-api", "--migrate-only"]   # see note below
    detach: false
    cleanup: true
```

> Note: `--migrate-only` is a planned flag (Phase 9 polish). Until it
> lands, the long-running container's normal startup migration is the
> only path; treat the first deploy as the migration step.

## Render the compose template

`compose.yml.j2.sample` is the canonical template — copy it into your
ansible-k roles tree and reference it from `docker_compose_v2`:

```yaml
- name: kcard | render compose
  ansible.builtin.template:
    src: kcard/compose.yml.j2
    dest: /datastore/kcard/compose.yml
    mode: "0640"

- name: kcard | start
  community.docker.docker_compose_v2:
    project_src: /datastore/kcard
    state: present
    pull: always
```

## Required ansible variables

```yaml
kcard_image_org: "<your-org>"
kcard_image_tag: "v0.1.0"
kcard_listen_port: 8080
kcard_cors_origins:
  - "https://kcard.example.com"
vault_kcard_db_url: "postgres://kcard:<password>@kubsdb.kubsdb-net:5432/kcard"
```

`vault_kcard_db_url` must live in an ansible-vault file — never commit
the plaintext URL. The compose template references it directly so the
secret never lands in plaintext on disk on the target host.

## Verifying

```sh
ssh <kcard-host>
docker ps --filter name=kcard
curl -fsS http://localhost:{{ kcard_listen_port }}/api/health
docker logs --tail=20 kcard
```

## Updating

Bump `kcard_image_tag` in the ansible-vars repo and rerun the play.
`pull: always` will fetch the new digest. Postgres data persists on the
shared `kubsdb` cluster — no migration is needed beyond what kcard runs
itself.
