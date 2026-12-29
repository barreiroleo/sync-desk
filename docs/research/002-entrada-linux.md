# 002 — GTK recibe clics, presión e inclinación del S Pen a través de Sunshine

Creada: 2026-12-29  
Modificada: 2026-12-29

Si una aplicación ignora la punta, compara primero los eventos del dispositivo virtual con los de un botón GTK. Inyectar otro clic de ratón podría duplicar las acciones donde la punta ya funciona.

Con la Galaxy Tab S10 FE, Moonlight 12.2, Sunshine 2026.914 y Hyprland 0.57.2, GTK registró 12 activaciones de botón con fuente `pen` y botón 1. La más breve duró 8 ms. Cuenta las señales `clicked`, porque un toque puede producir varias señales de presión del botón con la misma marca de tiempo.

En seis trazos, GTK recogió 824 muestras. La presión alcanzó 0,426. La inclinación X varió entre −0,477 y 0,568, y la Y entre −0,432 y 0,637. Son lecturas de GTK. El máximo observado no establece el límite del lápiz.

En una prueba independiente, `libvirtualhid Pen Tablet` alcanzó 2278/4096. La aplicación de diagnóstico Rune no registró el fin del trazo. Wayland anunció `zwp_tablet_manager_v2`, pero no se observó su enlace en la traza de esa prueba. El diagnóstico escuchaba arrastres, no clics. Queda pendiente aislar por qué Tresk ignora algunos toques. Estos datos no demuestran que Rune sea la causa.

Fuentes: [clics](data/clics.txt), [trazos](data/trazos.txt), [botón GTK](../../tools/tap.py), [lienzo GTK](../../tools/stroke-test.py) y [diagnóstico Rune](../../src/bin/pen-probe.rs), revisión `3c76441` de Rune.
