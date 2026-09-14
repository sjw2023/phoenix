## Stats.gd
## The "spine": base values + modifiers -> final computed stats. Items/passives/buffs ADD modifiers here.
class_name Stats
extends RefCounted

signal changed

var _base: Dictionary = {}
var _mods: Array[Modifier] = []
var _cache: Dictionary = {}
var _dirty: bool = true

func set_base(stat: StringName, value: float) -> void:
	_base[stat] = value
	_mark_dirty()

func get_base(stat: StringName) -> float:
	return _base.get(stat, 0.0)

func add_modifier(mod: Modifier) -> void:
	_mods.append(mod)
	_mark_dirty()

func add_modifiers(mods: Array) -> void:
	for m in mods:
		_mods.append(m)
	_mark_dirty()

func remove_modifiers_from_source(source: Variant) -> void:
	var kept: Array[Modifier] = []
	for m in _mods:
		if m.source != source:
			kept.append(m)
	_mods = kept
	_mark_dirty()

func get_value(stat: StringName) -> float:
	if _dirty:
		_recompute()
	return _cache.get(stat, _base.get(stat, 0.0))

func _mark_dirty() -> void:
	_dirty = true
	changed.emit()

func _recompute() -> void:
	_cache.clear()
	var names := {}
	for k in _base.keys():
		names[k] = true
	for m in _mods:
		names[m.stat] = true
	for stat in names.keys():
		_cache[stat] = _compute_stat(stat)
	_dirty = false

func _compute_stat(stat: StringName) -> float:
	var flat: float = _base.get(stat, 0.0)
	var increased: float = 0.0
	var more_mult: float = 1.0
	for m in _mods:
		if m.stat != stat:
			continue
		match m.type:
			Modifier.Type.FLAT:
				flat += m.value
			Modifier.Type.INCREASED:
				increased += m.value
			Modifier.Type.MORE:
				more_mult *= (1.0 + m.value)
	return flat * (1.0 + increased) * more_mult
