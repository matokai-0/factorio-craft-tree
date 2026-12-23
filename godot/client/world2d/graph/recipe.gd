extends Node2D

var c_consumed: Panel
var c_consume: Panel
var icon: TextureRect
var control: Control
var l_name: Label
var l_consume: Label
var l_use: Label
var l_consumed: Label
var l_used: Label

func init() -> int:
	c_consumed = $Control/PConsumed
	c_consume = $Control/PConsume
	icon = $Control/TextureRect
	control = $Control
	l_name = $Control/VBoxContainer/LName
	l_consume = $Control/VBoxContainer/LConsume
	l_use = $Control/VBoxContainer/LUse
	l_consumed = $Control/VBoxContainer/LConsumed
	l_used = $Control/VBoxContainer/LUsed

	if !control || !l_name || !l_consume || !l_use:
		printerr("label load fail")
		return -1
	return 0

func rescale(data_in: int):
	var scale = 64 + data_in / 2
	var vector_size = Vector2i(scale,scale)
	icon.custom_minimum_size = vector_size
	icon.custom_maximum_size = vector_size
	return

func set_icon(path: String) -> int:
	var image_raw = Image.load_from_file(path)
	if !image_raw:
		return 0
	var half_width = image_raw.get_width() / 2 + 4
	var image = image_raw.get_region(Rect2i(0, 0, half_width, image_raw.get_height()))

	var image_texture = ImageTexture.create_from_image(image)
	if !image_texture:
		printerr("ImageTexture.create_from_image() fail")
		return -1
	icon.texture = image_texture
	return 0

func set_recipe_name(data_in: String):
	l_name.text = data_in

func set_consume(data_in: int):
	if !data_in:
		l_consume.text = ""
		return
	l_consume.text = "consume " + str(data_in)
	rescale(data_in)

	var size = data_in
	var vector_size = Vector2i(size,size)
	c_consume.size = vector_size

func set_use_entity(data_in: int):
	if !data_in:
		l_use.text = ""
		return
	l_use.text = "use " + str(data_in)

func set_consumed(data_in: int):
	if !data_in:
		l_consumed.text = ""
		return
	l_consumed.text = "consumed " + str(data_in)

	var size = data_in
	var vector_size = Vector2i(size,size)
	c_consumed.size = vector_size

func set_used_entity(data_in: int):
	if !data_in:
		l_used.text = ""
		return
	l_used.text = "used " + str(data_in)
