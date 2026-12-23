extends CanvasLayer

var container: Container

func init() -> int:
	container = $Gui/VBoxContainer/MarginContainer
	if !container:
		printerr("container load fail")
		return -1

	var table_class = load("res://client/gui/table/table.tscn")
	if !table_class:
		printerr("table_class load fail")
		return -1

	var table = table_class.instantiate()
	if !table:
		printerr("table instantiate fail")
		return -1

	container.add_child(table)
	if table.init():
		printerr("table.init fail")
		return -3
	if table.sort_by_default():
		printerr("table.fill fail")
		return -4
	return 0


func _on_b_table_toggled(toggled_on: bool) -> void:
	if toggled_on: container.show()
	else: container.hide()
