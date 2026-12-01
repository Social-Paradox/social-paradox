# firmware

Firmware miernika CO₂: **M5StickC Plus2** (ESP32-PICO-V3-02) + **SCD41** (M5Stack CO2L Unit)
na kablu Grove. Rust + ESP-IDF (`esp-idf-svc`). Wymagania: [`../docs/brief-firmware.md`](../docs/brief-firmware.md).

| Katalog   | Co                                                                                   | Toolchain                    |
|-----------|--------------------------------------------------------------------------------------|------------------------------|
| `core/`   | czysta logika: sterownik SCD41 (`embedded-hal`), pętla decyzyjna czujnika, nadzór, harmonogram, CSV, flagi; testy na komputerze | Rust 1.100.1 (`rust-toolchain.toml`) |
| `device/` | program na ESP32: płytka, ekran, wątek czujnika, pętla główna                          | `esp` 1.97.0.0 (Xtensa)      |

## Stan

- **M0:** ekran „hello”, logi na porcie szeregowym 115200.
- **M1:** skan I²C, SCD41 w trybie okresowym (5 s), odczyt tylko po `data ready`,
  CSV na porcie szeregowym, flaga rozgrzewania (3 min). Ponowna inicjalizacja po
  3 kolejnych błędach odczytu albo po 15 s bez nowego pomiaru — każdy taki przypadek daje
  wiersz CSV z pustymi wartościami i bitem błędu, a ekran pokazuje „brak odczytu”.
  Wysokość (220 m), offset temperatury (4,0 °C) i ASC (włączone) ustawiane w RAM przy
  każdym starcie. Sterownik nie ma komendy zapisu do EEPROM, więc zapis jest niemożliwy.
- Czujnik działa we własnym wątku, który śpi dokładnie do następnego odpytania; blokujące
  komendy SCD41 (np. 500 ms przy stopie) nie zatrzymują pętli głównej. Ekran przerysowuje
  tylko zmienione wiersze.
- **Tryb pojedynczego pomiaru** (oszczędzanie baterii, przyszłość): `--features single-shot`.
  Na razie z tym samym rytmem co tryb okresowy; dłuższe przerwy dojdą razem z zasilaniem z baterii.
- **Tryb symulacji** (M4): jeszcze nie ma.

Format CSV (logi ESP-IDF zaczynają się od `I (`, `W (`, `E (`):

```
ms_since_boot,co2_ppm,temp_c,rh_pct,flags
12034,812,23.41,38.20,3
20000,,,,10
```

`flags`: bit0 rozgrzewanie, bit1 czas nieustawiony, bit2 trwa wietrzenie, bit3 błąd czujnika
(szkic, zamrażany razem z kontraktem BLE). Przy błędzie odczytu kolumny wartości są puste.

## Instalacja (raz)

Linux, macOS albo WSL na Windowsie. Wersje są przypięte; trzymaj się tych samych co CI
(`.github/workflows/ci.yml`):

```sh
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
cargo install espup@0.19.0 espflash@4.7.0 ldproxy@0.3.2
espup install --targets esp32 --std --toolchain-version 1.97.0.0
echo '. ~/export-esp.sh' >> ~/.profile && . ~/.profile
```

Toolchain dla `core/` instaluje się sam z `core/rust-toolchain.toml` (`rustup toolchain install`
w tym katalogu). Pierwszy build `device/` pobiera ESP-IDF v5.5.5 do `~/.espressif` (kilka GB,
kilkanaście minut); kolejne trwają sekundy–minuty.

### Windows

Natywnie potrzebne są **Visual Studio Build Tools z Windows SDK** (toolchain `esp` istnieje
na Windowsie tylko w wariancie MSVC) i krótka ścieżka do katalogu `target` (limit 260 znaków):
`$Env:CARGO_TARGET_DIR = "C:\sp-target"`.

Prościej: repo w **WSL** (`~/social-paradox`, otwierane w VS Code z rozszerzeniem WSL), a wgrywanie
z Windowsa `espflash.exe`, bo WSL nie widzi USB bez `usbipd`:

```powershell
espflash flash --port <PORT> --baud 921600 \\wsl$\Ubuntu\home\<user>\social-paradox\firmware\device\target\xtensa-esp32-espidf\release\social-paradox-fw
```

## Build, wgranie, podgląd

`<PORT>`: Windows `COMx` z Menedżera urządzeń („USB-Enhanced-SERIAL CH9102”),
Linux `/dev/ttyUSB0`, macOS `/dev/cu.wchusbserial*`.

```sh
cd firmware/device
cargo build --release
espflash flash --port <PORT> --baud 921600 target/xtensa-esp32-espidf/release/social-paradox-fw
```

Podgląd (115200, wyjście Ctrl+]) przez `pyserial` (`pip install pyserial`). `espflash monitor`
z tym M5Stickiem nie łączy się stabilnie (timeout `ReadReg`).

```sh
python -m serial.tools.miniterm <PORT> 115200
```

Monitor nie resetuje płytki, więc nagłówek CSV pojawia się dopiero po restarcie. Zapis do pliku
(Linux/macOS/WSL):

```sh
python -m serial.tools.miniterm <PORT> 115200 --raw | grep -E '^[0-9]|^ms_' > pomiary.csv
```

## Testy i kontrola jakości

```sh
cd firmware/core
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check

cd ../device
cargo fmt --check
cargo clippy --release -- -D warnings
cargo clippy --release --features single-shot -- -D warnings
```

CI uruchamia dokładnie to samo oraz build `device/`.

## Konfiguracja

- `device/src/config.rs`: wysokość, offset temperatury, ASC, interwały, progi nadzoru czujnika,
  pozycja głównej liczby na ekranie (`MAIN_NUMBER_Y` — ten egzemplarz ma martwy rząd pikseli na środku).
- `device/src/board.rs`: piny i geometria ekranu M5StickC Plus2.

## Piny (zweryfikowane w dokumentacji M5Stack, StickC-Plus2)

| Funkcja          | Pin            |
|------------------|----------------|
| Grove SDA / SCL  | G32 / G33      |
| HOLD (zasilanie) | G4             |
| Ekran ST7789V2   | MOSI G15, CLK G13, DC G14, RST G12, CS G5, podświetlenie G27 |
| Czerwona dioda   | G19 (wspólna z IR) |
| Brzęczyk         | G2             |
| Przyciski A/B/C  | G37 / G39 / G35 |

## Kopia firmware'u przed pierwszym wgraniem

```sh
espflash read-flash --port <PORT> 0 0x800000 kopia.bin
espflash write-bin --port <PORT> 0x0 kopia.bin
```
