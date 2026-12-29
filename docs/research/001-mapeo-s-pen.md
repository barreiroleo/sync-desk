# 001 — El S Pen necesita una salida explícita y una calibración distinta al duplicar

Creada: 2026-12-29  
Modificada: 2026-12-29

En Hyprland 0.57.2, vincula `libvirtualhid-pen-tablet` a la salida capturada con `relative_input=false`. Sin asignación, el centro de una tableta sintética cayó en X 4671 en un escritorio de 9344 píxeles. Al asignarla a la salida virtual situada en X 7040, cayó en X 8191, a un píxel del centro esperado.

La prueba física usó una Galaxy Tab S10 FE de 10,9″, Moonlight 12.2, Sunshine 2026.914 y escala 1. Al duplicar DP-5 de 2560 × 1440, la imagen ocupó 2304 × 1296 píxeles. Las bandas de 72 píxeles eran simétricas. Android indicaba que su barra de navegación de 84 píxeles estaba oculta.

En esa configuración, Y llegaba aproximadamente como `0,9 × Y esperada`. Restar una cantidad fija no corrige el error progresivo. La tableta virtual exponía 19200 × 10800 unidades a 28 unidades/mm. Mantener el ancho y reducir la altura activa al 90 % dio `active_area_size={685.714286,347.142857}` en milímetros.

| Prueba | Toques | Error medio | Máximo |
|---|---:|---:|---:|
| Extensión 2304 × 1440 | 7 | 0,44 mm | 0,78 mm |
| Duplicación sin compensar | 7 | 5,80 mm | 12,38 mm |
| Duplicación compensada | 10 | 0,47 mm | 0,82 mm |

Se midió la distancia al blanco más cercano, incluida la puntería manual. Para convertir a milímetros se usó la diagonal nominal y un factor de escala de 0,9 en duplicación. Faltan pruebas con otras relaciones de aspecto, rotación y escala fraccionaria. La prueba no identifica qué componente introdujo el factor vertical.

Fuentes: [extensión](data/extension.txt), [duplicación](data/duplicacion.txt) — primeros siete contactos sin compensar y diez siguientes compensados —, [blancos GTK](../../tools/pen-test.py) y [regla de entrada](../../src/session.rs), función `pen_rule`.
