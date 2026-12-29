"""Dibuja con presión y registra los rangos de cada trazo del lápiz."""

import math
import cairo
import gi

gi.require_version("Gtk", "3.0")
gi.require_version("Gdk", "3.0")
from gi.repository import Gdk, Gtk


class Canvas(Gtk.DrawingArea):
    def __init__(self):
        super().__init__()
        self.surface = cairo.ImageSurface(cairo.FORMAT_ARGB32, 2304, 1440)
        self.samples = []
        self.status = "Traza de suave a fuerte y luego inclina el lápiz hacia ambos lados"
        self.add_events(Gdk.EventMask.BUTTON_PRESS_MASK | Gdk.EventMask.BUTTON_RELEASE_MASK
                        | Gdk.EventMask.POINTER_MOTION_MASK)
        self.connect("button-press-event", self.start)
        self.connect("motion-notify-event", self.sample)
        self.connect("button-release-event", self.finish)
        self.connect("draw", self.paint)

    def start(self, widget, event):
        self.samples.clear()
        if event.get_source_device().get_source() == Gdk.InputSource.PEN:
            self.previous = (event.x, event.y)
            self.add_point(event)

    def sample(self, widget, event):
        if self.samples and event.get_source_device().get_source() == Gdk.InputSource.PEN:
            self.add_point(event)

    def add_point(self, event):
        axes = Gdk.AxisUse
        values = tuple(event.get_axis(axis) for axis in (axes.PRESSURE, axes.XTILT, axes.YTILT))
        self.samples.append(values)
        ctx = cairo.Context(self.surface)
        ctx.set_source_rgb(.25, .9, .8)
        ctx.set_line_width(2 + 44 * (values[0] or 0))
        ctx.set_line_cap(cairo.LINE_CAP_ROUND)
        ctx.move_to(*self.previous)
        self.previous = (event.x, event.y)
        ctx.line_to(*self.previous)
        ctx.stroke()
        self.queue_draw()

    def finish(self, widget, event):
        if not self.samples:
            return
        fields = [f"{len(self.samples)} muestras"]
        for label, column in zip(("Presión", "Tilt X", "Tilt Y"), zip(*self.samples)):
            data = [v for v in column if v is not None and math.isfinite(v)]
            span = f"{min(data):.3f} … {max(data):.3f}" if data else "sin datos"
            fields.append(f"{label}  {span}")
        self.status = "     ".join(fields)
        print(self.status, flush=True)
        self.samples.clear()
        self.queue_draw()

    def paint(self, widget, ctx):
        ctx.set_source_rgb(.03, .07, .12)
        ctx.paint()
        ctx.set_source_surface(self.surface, 0, 0)
        ctx.paint()
        ctx.set_source_rgb(1, 1, 1)
        ctx.set_font_size(32)
        ctx.move_to(60, 70)
        ctx.show_text(self.status)


if __name__ == "__main__":
    window = Gtk.Window(title="Sync Desk · Trazos")
    window.add(Canvas())
    window.connect("destroy", Gtk.main_quit)
    window.fullscreen()
    window.show_all()
    Gtk.main()
