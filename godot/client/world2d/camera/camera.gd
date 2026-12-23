# ai generated
extends Camera2D

@export_group("Movement")
@export var move_speed: float = 600.0          # screen pixels per second
@export var drag_button: MouseButton = MOUSE_BUTTON_MIDDLE

@export_group("Zoom")
@export var zoom_step: float = 1
@export var min_zoom: float = 0.0025
@export var max_zoom: float = 4
@export var zoom_smoothing: float = 12.0       # 0 = without smoothing

var _target_zoom: float = 1.0
var _dragging: bool = false


func _ready() -> void:
	_target_zoom = zoom.x


func _process(delta: float) -> void:
	_process_keyboard(delta)
	_process_zoom(delta)


func _process_keyboard(delta: float) -> void:
	var dir := Vector2.ZERO
	if Input.is_physical_key_pressed(KEY_W): dir.y -= 1
	if Input.is_physical_key_pressed(KEY_S): dir.y += 1
	if Input.is_physical_key_pressed(KEY_A): dir.x -= 1
	if Input.is_physical_key_pressed(KEY_D): dir.x += 1

	if dir != Vector2.ZERO:
		# Divide by zoom to keep on-screen speed constant regardless of zoom
		position += dir.normalized() * move_speed * delta / zoom.x


func _process_zoom(delta: float) -> void:
	var old_zoom := zoom.x
	var new_zoom := old_zoom

	if zoom_smoothing > 0.0:
		new_zoom = lerpf(old_zoom, _target_zoom, 1.0 - exp(-zoom_smoothing * delta))
		if absf(new_zoom - _target_zoom) < 0.0005:
			new_zoom = _target_zoom
	else:
		new_zoom = _target_zoom

	if is_equal_approx(new_zoom, old_zoom):
		return

	# Zoom toward cursor: keep the world point under the mouse fixed.
	var mouse_offset := get_viewport().get_mouse_position() - get_viewport_rect().size * 0.5
	position += mouse_offset * (1.0 / old_zoom - 1.0 / new_zoom)

	zoom = Vector2(new_zoom, new_zoom)


func _unhandled_input(event: InputEvent) -> void:
	if event is InputEventMouseButton:
		var mb := event as InputEventMouseButton

		if mb.button_index == drag_button:
			_dragging = mb.pressed
		elif mb.pressed:
			if mb.button_index == MOUSE_BUTTON_WHEEL_UP:
				_set_target_zoom(_target_zoom * (1.0 + zoom_step))
			elif mb.button_index == MOUSE_BUTTON_WHEEL_DOWN:
				_set_target_zoom(_target_zoom / (1.0 + zoom_step))

	elif event is InputEventMouseMotion and _dragging:
		var mm := event as InputEventMouseMotion
		position -= mm.relative / zoom.x


func _set_target_zoom(value: float) -> void:
	_target_zoom = clampf(value, min_zoom, max_zoom)
