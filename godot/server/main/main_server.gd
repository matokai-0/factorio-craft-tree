extends Node

var recipes_path: String = "data-raw-dump.json"

func init() -> int:
	var data_raw_gd = DataRawGD.new()
	if !data_raw_gd:
		printerr("DataRawGD.new() fail")
		return -1
	if data_raw_gd.init(recipes_path):
		printerr("data_raw_gd.init fail")
		return -1
	CommonGlobals.data_raw = data_raw_gd
	return 0
