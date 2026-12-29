"""Vincula una tableta de Hyprland a una salida activa durante la sesión."""

import argparse
import json
import re
import subprocess
import time


def query(name):
    return json.loads(subprocess.check_output(["hyprctl", "-j", name]))


def geometry(output):
    monitor = next((m for m in query("monitors") if m["name"] == output), None)
    if not monitor:
        raise SystemExit(f"Salida inactiva: {output}")
    return tuple(monitor[k] for k in ("width", "height", "scale", "transform", "x", "y"))


def apply(rule):
    result = subprocess.check_output(["hyprctl", "eval", rule], text=True).strip()
    if result != "ok":
        raise SystemExit(result)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", nargs="?")
    parser.add_argument("--pen", help="Nombre exacto de la tableta virtual")
    parser.add_argument("--native", action="store_true", help="2304 × 1440 en salida HEADLESS")
    args = parser.parse_args()
    pens = [t["name"] for t in query("devices")["tablets"]]
    if not args.output:
        print("Salidas:", [m["name"] for m in query("monitors")])
        print("Tabletas:", pens)
        return
    if not re.fullmatch(r"[\w.-]+", args.output):
        parser.error("Nombre de salida no válido")
    if args.pen and (pens.count(args.pen) != 1 or not re.fullmatch(r"[\w .:+()-]+", args.pen)):
        parser.error(f"Se necesita una tableta inequívoca. Disponibles: {pens}")
    if not args.native and not args.pen:
        parser.error("Indica --native o --pen")
    configure(args)


def configure(args):
    output = args.output
    before = geometry(output)
    if args.native:
        if not re.fullmatch(r"HEADLESS-\d+", output) or before[3] != 0:
            raise SystemExit("Se requiere una salida HEADLESS horizontal sin rotación.")
        x, y = before[-2:]
        apply(f'hl.monitor({{output="{output}",mode="2304x1440@60",'
              f'position="{x}x{y}",scale=1}})')
        time.sleep(2)
    current = geometry(output)
    if args.native and current[:4] != (2304, 1440, 1, 0):
        raise SystemExit(f"Revisa el perfil del gestor de pantallas. Geometría: {current}")
    print(output, current)
    if args.pen:
        apply(f'hl.device({{name="{args.pen}",output="{output}",relative_input=false}})')
        if current != geometry(output):
            raise SystemExit("Cambió la geometría. Repite la asignación.")
        print("Regla enviada. Comprueba el centro y las cuatro esquinas con el lápiz.")


if __name__ == "__main__":
    main()
