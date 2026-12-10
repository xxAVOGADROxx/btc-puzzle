#!/usr/bin/env bash
# Instala la lotería para que arranque sola con el PC (WSL + systemd).
#   1. compila e instala el binario en ~/.cargo/bin/loteria
#   2. instala y activa el servicio de usuario systemd (nice 19, planificador idle)
#   3. activa "linger" para que el servicio arranque sin abrir una terminal
#   4. (WSL) pone un .vbs en la carpeta Inicio de Windows que arranca WSL al iniciar sesión
set -euo pipefail
cd "$(dirname "$0")/.."

cargo install --path . --bin loteria --locked --force

mkdir -p ~/.config/systemd/user
cp deploy/loteria.service ~/.config/systemd/user/loteria.service
loginctl enable-linger "$USER"
export XDG_RUNTIME_DIR="${XDG_RUNTIME_DIR:-/run/user/$(id -u)}"
systemctl --user daemon-reload
systemctl --user enable --now loteria.service
echo "servicio: $(systemctl --user is-active loteria.service)"

if [[ -n "${WSL_DISTRO_NAME:-}" ]]; then
  winuser=$(/mnt/c/Windows/System32/cmd.exe /c 'echo %USERNAME%' 2>/dev/null | tr -d '\r')
  startup="/mnt/c/Users/$winuser/AppData/Roaming/Microsoft/Windows/Start Menu/Programs/Startup"
  if [[ -d "$startup" ]]; then
    sed "s/__DISTRO__/$WSL_DISTRO_NAME/" deploy/windows/btc-puzzle-wsl.vbs > "$startup/btc-puzzle-wsl.vbs"
    echo "Windows: WSL arrancará al iniciar sesión ($startup/btc-puzzle-wsl.vbs)"
  else
    echo "aviso: no encontré la carpeta Inicio de Windows; copia deploy/windows/btc-puzzle-wsl.vbs a mano"
  fi
fi

echo
echo "ver:     journalctl --user -u loteria -f"
echo "parar:   systemctl --user stop loteria      (no arrancar más: disable)"
echo "quitar:  ./deploy/uninstall.sh"
