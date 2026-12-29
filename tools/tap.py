import gi
gi.require_version("Gtk","3.0")
from gi.repository import Gtk
window=Gtk.Window(title="Sync Desk · Clic")
button=Gtk.Button(label="Toca aquí una vez con la punta del S Pen")
button.set_size_request(580,220)
box=Gtk.Alignment.new(.5,.5,0,0)
box.add(button)
window.add(box)
def event(widget,e,phase):
    print(phase,e.time,e.button,e.get_source_device().get_source().value_nick,flush=True)
    return False
count=0
def click(widget):
    global count
    count+=1
    print("click",count,flush=True)
    widget.set_label(f"Clics registrados: {count}")
button.connect("button-press-event",event,"down")
button.connect("button-release-event",event,"up")
button.connect("clicked",click)
window.connect("destroy",Gtk.main_quit)
window.fullscreen()
window.show_all()
Gtk.main()
