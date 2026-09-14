// Automation test for the stat aggregation spine.
// Run from the editor: Window -> Test Automation -> search "Phoenix.Stats.Aggregation" -> Start Tests.
// (Editor-only; compiled out of shipping builds.)

#include "Misc/AutomationTest.h"
#include "Stats/StatsComponent.h"

#if WITH_DEV_AUTOMATION_TESTS

IMPLEMENT_SIMPLE_AUTOMATION_TEST(
	FPhoenixStatsAggregationTest,
	"Phoenix.Stats.Aggregation",
	EAutomationTestFlags::EditorContext | EAutomationTestFlags::EngineFilter)

bool FPhoenixStatsAggregationTest::RunTest(const FString& Parameters)
{
	UStatsComponent* S = NewObject<UStatsComponent>();

	S->SetBase("life", 50.0f);
	S->SetBase("physical_damage", 5.0f);

	const FName Sword = "Sword_A";
	S->AddModifiers({
		FStatModifier("physical_damage", EModifierType::Flat, 12.0f, Sword),
		FStatModifier("physical_damage", EModifierType::Increased, 0.20f, Sword),
	});

	const FName Passive = "Passive_1";
	S->AddModifiers({
		FStatModifier("physical_damage", EModifierType::More, 0.20f, Passive),
		FStatModifier("life", EModifierType::Flat, 30.0f, Passive),
	});

	// (5 + 12) * (1 + 0.20) * (1 + 0.20) = 24.48
	TestEqual(TEXT("physical_damage with sword+passive"), S->GetValue("physical_damage"), 24.48f, 0.01f);
	// (50 + 30) * 1 * 1 = 80
	TestEqual(TEXT("life with passive"), S->GetValue("life"), 80.0f, 0.01f);

	S->RemoveModifiersFromSource(Sword);
	// 5 * 1 * (1 + 0.20) = 6.0  (passive MORE remains; sword flat+increased gone)
	TestEqual(TEXT("physical_damage after unequip"), S->GetValue("physical_damage"), 6.0f, 0.01f);

	return true;
}

#endif // WITH_DEV_AUTOMATION_TESTS
