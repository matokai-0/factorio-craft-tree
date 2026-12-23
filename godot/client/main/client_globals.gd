extends Node

var line2d_texture: CanvasTexture
var line_gradient: Gradient

func _ready() -> void:
	line_gradient = Gradient.new()
	line_gradient.reverse()

	line2d_texture = load("res://client/data/ct_arrow.tres")
