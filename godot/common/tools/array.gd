

static func get_sorted_indexes(items: Array) -> Array[int]:
	var items_sorted: Array = items.duplicate()
	items_sorted.sort()
	var indexes: Array[int] = []

	for item in items_sorted:
		var index = items.find(item)
		indexes.push_back(index)
	return indexes


static func get_copy_sorted_by_indexes(array_in: Array, array_indexes: Array[int]) -> Array:
	var array_out: Array = []
	for index in array_indexes:
		if array_in.size() < index:
			print("out of array: ", index)
			continue
		array_out.push_back(array_in[index])
	return array_out
