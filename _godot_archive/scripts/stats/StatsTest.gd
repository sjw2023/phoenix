## StatsTest.gd — attach to a Node in an empty scene, run, check Output for 3 PASS lines.
extends Node

func _ready() -> void:
	var s := Stats.new()
	s.set_base(&"life", 50.0)
	s.set_base(&"physical_damage", 5.0)

	var sword := "SWORD_A"
	s.add_modifiers([
		Modifier.new(&"physical_damage", Modifier.Type.FLAT, 12.0, sword),
		Modifier.new(&"physical_damage", Modifier.Type.INCREASED, 0.20, sword),
	])
	var passive := "PASSIVE_1"
	s.add_modifiers([
		Modifier.new(&"physical_damage", Modifier.Type.MORE, 0.20, passive),
		Modifier.new(&"life", Modifier.Type.FLAT, 30.0, passive),
	])

	_check("physical_damage with sword+passive", s.get_value(&"physical_damage"), 24.48)
	_check("life with passive", s.get_value(&"life"), 80.0)

	s.remove_modifiers_from_source(sword)
	_check("physical_damage after unequip", s.get_value(&"physical_damage"), 6.0)

	print("StatsTest done.")

func _check(label: String, got: float, expected: float) -> void:
	var ok := is_equal_approx(got, expected)
	print(("PASS " if ok else "FAIL ") + label + " -> got %.2f, expected %.2f" % [got, expected])
