# 003 — La detección de NVENC no garantiza que Sunshine pueda codificar una salida virtual

Creada: 2026-12-29  
Modificada: 2026-12-29

Comprueba que el cliente recibe vídeo después de conectar. En Hyprland 0.57.2 con Intel Iris Xe, RTX 4070 Mobile y Sunshine `2026.914.233613-1`, Sunshine detectó NVENC, pero al transmitir `HEADLESS-91` con `capture=wlr` y `hevc_nvenc` registró `Couldn't import RGB Image: 00003004` y `Could not convert image`. Moonlight 12.2 quedó en negro.

`encoder=software` y `sw_preset=ultrafast` dieron imagen con H.264 en la salida virtual y en DP-5. La prueba no aísla si falló la importación entre GPU, el formato o el codificador. No se midió latencia.

Usa el nombre de la salida que enumera `wlgrab`. Para duplicar, captura directamente la física. En la salida virtual, el registro mostró `Selected monitor []` pese a transmitir correctamente los blancos. Verifica la imagen antes de atribuir el problema al selector.

Con DMS activo, una salida configurada inmediatamente al crearla volvió de 2304 × 1440 a 1920 × 1080. Aplicar el modo dos segundos después y comprobar la geometría funcionó en este equipo. El plazo no garantiza que DMS haya terminado en otros entornos. DMS conservó referencias al conector después de retirarlo.

Fuentes: [inicio y verificación](../../src/session.rs), funciones `prepare`, `serve` y `verify`. Observaciones de la sesión del 29 de diciembre de 2026 en la Galaxy Tab S10 FE por Wi-Fi.
