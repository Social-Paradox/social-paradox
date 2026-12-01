# firmware

Firmware miernika CO₂: **M5StickC Plus2** (ESP32-PICO-V3-02) + **SCD41** (M5Stack CO2L Unit)
na kablu Grove. Rust + ESP-IDF (`esp-idf-svc`). Wymagania: [`../docs/brief-firmware.md`](../docs/brief-firmware.md).

| Katalog   | Co                                                                         | Toolchain           |
|-----------|----------------------------------------------------------------------------|---------------------|
| `core/`   | czysta logika (CSV, flagi, nadzór czujnika), testy na komputerze           | Rust stable         |
| `device/` | program na ESP32: ekran, I²C, czujnik, pętla główna                        | `esp` (Xtensa)      |

## Stan

- **M0:** ekran „hello”, logi na porcie szeregowym 115200.
- **M1:** skan I²C, SCD41 w trybie okresowym (5 s), odczyt tylko po `data ready`,
  CSV na porcie szeregowym, flaga rozgrzewania (3 min), ponowna inicjalizacja po
  3 kolejnych błędach albo 15 s bez danych. Wysokość (220 m) i offset temperatury (4,0 °C)
  ustawiane w RAM przy każdym starcie — nic nie jest zapisywane do EEPROM czujnika.
  ASC zostaje włączone (ustawienie fabryczne).

Format CSV (pierwsza linia to nagłówek, logi ESP-IDF zaczynają się od `I (`, `W (`, `E (`):

```
ms_since_boot,co2_ppm,temp_c,rh_pct,flags
12034,812,23.41,38.20,3
```

`flags`: bit0 rozgrzewanie, bit1 czas nieustawiony, bit2 trwa wietrzenie, bit3 błąd czujnika
(szkic, zamrażany razem z kontraktem BLE). Przy błędzie odczytu kolumny wartości są puste.

## Instalacja (raz)

Linux, macOS albo WSL na Windowsie:

```sh
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh   # Rust (stable)
cargo install espup espflash ldproxy                              # albo binarki z GitHub Releases
espup install --targets esp32 --std                               # toolchain `esp` (Xtensa)
. ~/export-esp.sh                                                  # w każdym nowym terminalu
```

Pierwszy build pobiera ESP-IDF v5.5.5 do `~/.espressif` (kilka GB, kilkanaście minut).
Kolejne buildy trwają sekundy–minuty.

### Windows

Natywnie potrzebne są **Visual Studio Build Tools z Windows SDK** (toolchain `esp` istnieje
na Windowsie tylko w wariancie MSVC) i krótka ścieżka do katalogu `target` (limit 260 znaków):

```powershell
$Env:CARGO_TARGET_DIR = "C:\sp-target"
```

Prościej: buduj w **WSL** (Ubuntu), a wgrywaj z Windowsa `espflash.exe` — WSL nie widzi USB
bez dodatkowej konfiguracji:

```sh
# WSL
cd /mnt/c/.../social-paradox/firmware/device
CARGO_TARGET_DIR=~/sp-target cargo build --release
```

```powershell
# Windows (PowerShell), port z Menedżera urządzeń: "USB-Enhanced-SERIAL CH9102 (COMx)"
espflash flash --port COM10 --baud 921600 --monitor \\wsl$\Ubuntu\home\<user>\sp-target\xtensa-esp32-espidf\release\social-paradox-fw
```

W Git Bash `cargo test` dla `core/` może trafić na `link.exe` z Gita zamiast linkera MSVC —
uruchamiaj z PowerShella.

## Build, wgranie, monitor

```sh
cd firmware/device
cargo build --release
espflash flash --monitor --baud 921600 target/xtensa-esp32-espidf/release/social-paradox-fw
# albo jednym poleceniem (runner z .cargo/config.toml):
cargo run --release
```

Podgląd portu szeregowego (115200) przez `pyserial` (`pip install pyserial`, jest też w pakiecie `esptool`).
Port: Windows `COMx` z Menedżera urządzeń, Linux `/dev/ttyUSB0`, macOS `/dev/cu.wchusbserial*`.
Wyjście: Ctrl+]. `espflash monitor` z tym M5Stickiem nie łączy się stabilnie (timeout `ReadReg`).

```sh
python -m serial.tools.miniterm COM10 115200
```

Monitor nie resetuje płytki, więc nagłówek CSV widać tylko po restarcie (przycisk zasilania
albo ponowne wgranie). Zapis CSV do pliku (Linux/macOS/WSL):

```sh
python -m serial.tools.miniterm /dev/ttyUSB0 115200 --raw | grep -E '^[0-9]|^ms_' > pomiary.csv
```

## Testy

```sh
cd firmware/core
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

CI (`.github/workflows/ci.yml`) uruchamia to samo dla `core/`, a dla `device/` — `fmt`,
`clippy` i build na ESP32.

## Konfiguracja

`device/src/config.rs`: wysokość, offset temperatury, interwały, progi nadzoru czujnika,
pozycja głównej liczby na ekranie (`MAIN_NUMBER_Y` — ten egzemplarz ma martwy rząd pikseli
na środku).

## Piny (zweryfikowane w dokumentacji M5Stack, StickC-Plus2)

| Funkcja          | Pin            |
|------------------|----------------|
| Grove SDA / SCL  | G32 / G33      |
| HOLD (zasilanie) | G4             |
| Ekran ST7789V2   | MOSI G15, CLK G13, DC G14, RST G12, CS G5, podświetlenie G27 |
| Czerwona dioda   | G19 (wspólna z IR) |
| Brzęczyk         | G2             |
| Przyciski A/B/C  | G37 / G39 / G35 |

## Przywrócenie poprzedniego firmware'u

Kopia pamięci sprzed pierwszego wgrania (Bruce) leży lokalnie u właściciela urządzenia,
poza repo. Wgranie: `espflash write-bin --port COMx 0x0 <plik>.bin`.
