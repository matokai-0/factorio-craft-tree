extends Node

var world2d: Node2D
var gui

func init()-> int:
	if init_world2d(): return -1
	if init_gui(): return -1
	return 0


#region private
func init_world2d()-> int:
	var world2d_class = load("res://client/world2d/world2d.tscn")
	if !world2d_class:
		printerr("world2d_class load fail")
		return -1
	world2d = world2d_class.instantiate()
	if !world2d:
		printerr("world2d_class.instantiate fail")
		return -1
	if world2d.init():
		printerr("world2d.init fail")
		return -1
	add_child(world2d)
	return 0

func init_gui()-> int:
	var gui_class = load("res://client/gui/gui.tscn")
	if !gui_class:
		printerr("gui_class load fail")
		return -1
	gui = gui_class.instantiate()
	if !gui:
		printerr("gui_class.instantiate fail")
		return -1
	if gui.init():
		printerr("gui.init fail")
		return -1
	add_child(gui)
	return 0
