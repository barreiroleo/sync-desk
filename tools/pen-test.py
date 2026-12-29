"""Muestra cinco blancos y mide la posición y la presión recibidas por GTK."""

import math
import gi

gi.require_version("Gtk", "3.0")
gi.require_version("Gdk", "3.0")
from gi.repository import Gdk, Gtk


class Targets(Gtk.DrawingArea):
    def __init__(self):
        super().__init__()
        self.status = "Toca cada centro con el S Pen"
        self.add_events(Gdk.EventMask.BUTTON_PRESS_MASK)
        self.connect("button-press-event", self.record)
        self.connect("draw", self.draw_targets)

    def targets(self):
        w, h = self.get_allocated_width(), self.get_allocated_height()
        return [(w / 2, h / 2), (90, 90), (w - 90, 90),
                (90, h - 90), (w - 90, h - 90)]

    def record(self, widget, event):
        x, y = min(self.targets(), key=lambda p: math.dist(p, (event.x, event.y)))
        print("contact", event.x, event.y, flush=True)
        pressure = event.get_axis(Gdk.AxisUse.PRESSURE)
        value = f"{pressure:.3f}" if pressure is not None else "sin datos"
        source = event.get_source_device().get_source().value_nick
        self.status = (f"{source}   Δx {event.x-x:+.1f} px   Δy {event.y-y:+.1f} px"
                       f"   Presión {value}")
        print(x, y, self.status, flush=True)
        self.queue_draw()

    def draw_targets(self, widget, ctx):
        ctx.set_source_rgb(.03, .07, .12)
        ctx.paint()
        ctx.set_source_rgb(.25, .9, .8)
        for x, y in self.targets():
            for radius in (5, 25, 48):
                ctx.arc(x, y, radius, 0, math.tau)
                ctx.stroke()
        ctx.set_font_size(32)
        ctx.move_to(180, 100)
        ctx.show_text("Sync Desk    /    " + self.status)


window = Gtk.Window(title="Sync Desk · S Pen")
window.add(Targets())
window.connect("destroy", Gtk.main_quit)
window.fullscreen()
window.show_all()
Gtk.main()
