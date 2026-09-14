## Modifier.gd
## A single stat modifier granted by some source (an item, a passive node, a buff).
class_name Modifier
extends RefCounted

## FLAT adds a raw amount; INCREASED are summed into one additive bucket; each MORE multiplies separately.
enum Type { FLAT, INCREASED, MORE }

var stat: StringName      ## which stat, e.g. &"fire_damage"
var type: Type            ## FLAT / INCREASED / MORE
var value: float          ## FLAT = raw amount; INCREASED/MORE = fraction (0.15 == 15%)
var source: Variant       ## who granted it — used to remove it later

func _init(_stat: StringName, _type: Type, _value: float, _source: Variant = null) -> void:
	stat = _stat
	type = _type
	value = _value
	source = _source

func _to_string() -> String:
	var kind := ["FLAT", "INCREASED", "MORE"][type]
	return "Modifier(%s %s %s from %s)" % [stat, kind, value, source]
