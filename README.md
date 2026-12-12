# Blockium Launcher — kaynak kodu

Blockium Launcher, açık kaynak **Modrinth App** (`modrinth/code` → `packages/app-lib` / `apps/app`) temeli üzerine kurulu bağımsız bir Minecraft başlatıcıdır. Bu depo, Blockium'a özel değişiklikleri içeren kaynak kodu yayınlar.

> Bu depo Modrinth ekibiyle bağlantılı değildir. "Modrinth", Modrinth ekibinin ticari markasıdır; burada yalnızca üzerine kurulduğumuz projeyi belirtmek için anılır.

## Bu depoda ne var, ne yok

Blockium yalnızca masaüstü başlatıcıyı dağıtır. Monorepo'nun launcher ile ilgisi olmayan ve depoyu gereksiz büyüten parçaları bu yayına **dahil edilmemiştir**:

| Hariç tutulan | Neden |
| --- | --- |
| `apps/frontend` | Modrinth web sitesi (launcher için gerekli değil) |
| `packages/blog` | Blog içeriği ve medyası |
| `apps/labrinth` | Modrinth API sunucusu |
| `packages/modrinth-sandbox/agent/obfuscation/mappings.tar.zst` | Üretilen büyük eşleme arşivi |

Launcher'ın ihtiyaç duyduğu her şey (`apps/app`, `apps/app-frontend`, `packages/app-lib`, `packages/ui`, `packages/assets` ve diğer `packages/*`) buradadır. Hariç tutulan parçalar upstream [Modrinth/code](https://github.com/modrinth/code) deposunda bulunur.

`mappings.tar.zst` dosyası sandbox ajanı derlenirken üretilir/indirilir; eksikse `packages/modrinth-sandbox/agent` derleme adımı bunu oluşturur.

## Blockium'a özel değişiklikler

- **Oyun içi sponsor sunucular:** Yönetim panelinden tanımlanan sponsor sunucular her profilin `servers.dat` dosyasına `★` ile yazılır. Oyuncu bunları düzenleyemez/silemez; oyun açıkken launcher dosyayı düzenli aralıklarla denetleyip eksilen kayıtları geri yazar. Bu davranış Minecraft sürümünden ve mod yükleyicisinden **bağımsızdır** (eklenti gerektirmez). İlgili kod: `packages/app-lib/src/api/instance/synced_servers/`.
- **Paylaş sekmesi kaldırıldı.**

## Geliştirme

Gereksinimler: Node.js + `pnpm`, Rust (stable), Tauri ön koşulları.

```bash
pnpm install
pnpm tauri dev      # geliştirme
pnpm tauri build    # üretim derlemesi
```

Ayrıntılı geliştirme notları upstream [Modrinth docs](https://docs.modrinth.com/contributing/theseus/) üzerinden takip edilebilir.

## Lisans

Bu proje **GPL-3.0** lisansı altındadır; temel alınan `modrinth/code` ile aynı lisansı korur. Ayrıntılar için [COPYING.md](COPYING.md) ve uygulama/lisans metinleri için [apps/app/LICENSE](apps/app/LICENSE) dosyalarına bakın. Modrinth marka ve logosuna ilişkin kısıtlamalar upstream copying guidelines'ta belirtilmiştir.
