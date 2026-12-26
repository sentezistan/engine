# Temizlik adayları

Yalnız liste. Hiçbiri silinmedi.

## Dallar (main = 42a6bea temel alındı)

| Dal | main dışı commit | Son commit | Öneri |
|---|---|---|---|
| `assets/quaternius-incoming` | 1 | 2026-12-19 | main dışında commit var; bakmadan silme |
| `backup/pre-rewrite` | 78 | 2026-12-19 | main dışında commit var; bakmadan silme |
| `ci-output` | 1 | 2026-12-21 | main dışında commit var; bakmadan silme |
| `codex/studio-data-audit-470` | 0 | 2026-12-25 | birleşmiş, silinebilir |
| `codex/studio-textures-g2` | 0 | 2026-12-25 | birleşmiş, silinebilir |
| `debug/ci-log` | 4 | 2026-12-19 | main dışında commit var; bakmadan silme |
| `feature/starter-character` | 0 | 2026-12-26 | birleşmiş, silinebilir |
| `fix/camera-subject` | 0 | 2026-12-26 | birleşmiş, silinebilir |
| `fix/selection-character` | 0 | 2026-12-26 | birleşmiş, silinebilir |
| `g1` | 0 | 2026-12-25 | birleşmiş, silinebilir |
| `recover/arena-work` | 2 | 2026-12-19 | main dışında commit var; bakmadan silme |
| `textures` | 1 | 2026-12-25 | main dışında commit var; bakmadan silme |
| `ui-v2-data-driven` | 1 | 2026-11-30 | main dışında commit var; bakmadan silme |
| `wip/engine-runtime` | 0 | 2026-12-26 | birleşmiş, silinebilir |
| `wip/il-04` | 1 | 2026-12-26 | main dışında commit var; bakmadan silme |
| `wip/script-editor` | 0 | 2026-12-26 | birleşmiş, silinebilir |
| `wip/studio-screen-gui` | 0 | 2026-12-26 | birleşmiş, silinebilir |

## Görüntüler (`shots/`, yaklaşık 19 MB)

- `anim-walk-*.png`, `anim-walk-noanimate-*.png`, `anim-track-*.png`: kare dizileri; `anim-idle/jump` dışında belge kanıtı gerekmiyorsa silinebilir.
- `gfx-*-before-*.png` / `gfx-*-after-*.png`: eski önce/sonra karşılaştırmaları.
- `01-07-*.png`: `scripts/shots.sh` ile yeniden üretilebilir.
- Silmeden önce `grep -r "shots/<ad>" docs scripts crates` ile bağlantıyı denetle.

## Belgeler

- `docs/DEVIR.md`: PR zorunluluğu artık geçersiz; içeriği AGENTS.md ile örtüşüyor.
- `docs/AUDIT-PLAN.md`, `docs/AUDIT.md`, `docs/audit/`, `docs/audit-violations-baseline.txt`: kapanmış denetim turlarının kayıtları.
- `docs/archive/`: tarihsel; güncel bilgi için kullanılmaz.
- `docs/RELEASE-NOTES.md`, `docs/PLAN.md`, `docs/ROADMAP.md`: güncelliği gözden geçirilmeli.
