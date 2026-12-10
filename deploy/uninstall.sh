#!/usr/bin/env bash
# Deshace install.sh (no borra el historial en ~/.local/state/btc-puzzle).
set -uo pipefail
export XDG_RUNTIME_DIR="${XDG_RUNTIME_DIR:-/run/user/$(id -u)}"
systemctl --user disable --now loteria.service
rm -f ~/.config/systemd/user/loteria.service
systemctl --user daemon-reload
if [[ -n "${WSL_DISTRO_NAME:-}" ]]; then
  winuser=$(/mnt/c/Windows/System32/cmd.exe /c 'echo %USERNAME%' 2>/dev/null | tr -d '\r')
  rm -f "/mnt/c/Users/$winuser/AppData/Roaming/Microsoft/Windows/Start Menu/Programs/Startup/btc-puzzle-wsl.vbs"
fi
echo "desinstalado.  (linger sigue activo: 'loginctl disable-linger' si no lo usas para otra cosa)"
