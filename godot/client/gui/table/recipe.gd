extends Container

var l_name: Label
var l_consume: Label
var l_use_entity: Label
var l_consumed: Label
var l_used_entity: Label

func init() -> int:
	l_name = $HBoxContainer/LName
	l_consume = $HBoxContainer/LConsume
	l_use_entity = $HBoxContainer/LUseEntity
	l_consumed = $HBoxContainer/LConsumed
	l_used_entity = $HBoxContainer/LUsedEntity
	if !l_name || !l_consume || !l_use_entity || !l_consumed || !l_used_entity:
		printerr("label load fail")
		return -1
	return 0


func set_recipe_name(data_in: String):
	l_name.text = data_in

func set_recipe_consume(data_in: int):
	l_consume.text = str(data_in)

func set_recipe_use_entity(data_in: int):
	l_use_entity.text = str(data_in)

func set_recipe_consumed(data_in: int):
	l_consumed.text = str(data_in)

func set_recipe_used_entity(data_in: int):
	l_used_entity.text = str(data_in)
