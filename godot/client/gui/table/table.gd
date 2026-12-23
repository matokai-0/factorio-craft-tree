extends Control

var container: VBoxContainer
var items: Array[Control] = []

func init() -> int:
	# init table
	container = $MarginContainer/ScrollContainer/VBoxContainer/VBoxContainer
	if !container:
		printerr("container load fail")
		return -1

	var ui_recipe_class = load("res://client/gui/table/recipe.tscn")
	if !ui_recipe_class:
		printerr("ui_recipe_class load fail")
		return -1

	# create ui_recipes
	for _name in CommonGlobals.data_raw.get_recipe_names():
		var ui_recipe = ui_recipe_class.instantiate()
		if !ui_recipe:
			printerr("ui_recipe_class.instantiate fail")
			return -1
		if ui_recipe.init():
			printerr("ui_recipe.init fail")
			return -1
		container.add_child(ui_recipe)
	return 0


func fill_ui_recipe(index_ui: int, name_recipe: String):
	var ui_recipe = container.get_child(index_ui)
	ui_recipe.set_recipe_name(name_recipe)
	ui_recipe.set_recipe_consume(CommonGlobals.data_raw.get_recipe_consume(name_recipe))
	ui_recipe.set_recipe_use_entity(CommonGlobals.data_raw.get_recipe_use_entity(name_recipe))
	ui_recipe.set_recipe_consumed(CommonGlobals.data_raw.get_recipe_consumed(name_recipe))
	ui_recipe.set_recipe_used_entity(CommonGlobals.data_raw.get_recipe_used_entity(name_recipe))



# sorting --------

func sort_by_default() -> int:
	var index = 0
	for name in CommonGlobals.data_raw.get_recipe_names():
		fill_ui_recipe(index, name)
		index += 1
	return 0

func sort_by(indexes: Array[int]):
	var names = CommonGlobals.data_raw.get_recipe_names()
	var iteration = 0
	for index in indexes:
		var name = names[index]
		fill_ui_recipe(iteration, names[index])
		iteration += 1

func sort_by_consume():
	var indexes = CommonGlobals.data_raw.get_sorted_by_consume()
	indexes.reverse()
	sort_by(indexes)

func sort_by_use_entity():
	var indexes = CommonGlobals.data_raw.get_sorted_by_use_entity()
	indexes.reverse()
	sort_by(indexes)

func sort_by_consumed():
	var indexes = CommonGlobals.data_raw.get_sorted_by_consumed()
	indexes.reverse()
	sort_by(indexes)

func sort_by_used_entity():
	var indexes = CommonGlobals.data_raw.get_sorted_by_used_entity()
	indexes.reverse()
	sort_by(indexes)


func _on_b_name_pressed() -> void:
	sort_by_default()

func _on_b_consume_pressed() -> void:
	sort_by_consume()

func _on_b_use_pressed() -> void:
	sort_by_use_entity()

func _on_b_consumed_pressed() -> void:
	sort_by_consumed()

func _on_b_used_pressed() -> void:
	sort_by_used_entity()
