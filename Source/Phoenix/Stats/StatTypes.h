#pragma once

#include "CoreMinimal.h"
#include "StatTypes.generated.h"

/**
 * How a modifier combines into a stat.
 * FLAT adds a raw amount; INCREASED values are summed into one additive bucket;
 * each MORE multiplies separately. This mirrors Path of Exile's damage math.
 */
UENUM(BlueprintType)
enum class EModifierType : uint8
{
	Flat		UMETA(DisplayName = "Flat"),
	Increased	UMETA(DisplayName = "Increased"),
	More		UMETA(DisplayName = "More")
};

/**
 * A single stat modifier granted by some source (an item, a passive node, a buff).
 *
 * Stat is an FName key (e.g. "physical_damage") — the C++ analog of Godot's StringName.
 * Source identifies who granted it, so all modifiers from one source can be removed
 * together on unequip / respec / buff-expire. Using an FName source keeps this trivially
 * testable; in gameplay you can pass the item's unique tag/GUID, or switch to a
 * TWeakObjectPtr<UObject> if you prefer pointer identity.
 */
USTRUCT(BlueprintType)
struct FStatModifier
{
	GENERATED_BODY()

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Stats")
	FName Stat = NAME_None;

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Stats")
	EModifierType Type = EModifierType::Flat;

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Stats")
	float Value = 0.0f;

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Stats")
	FName Source = NAME_None;

	FStatModifier() {}

	FStatModifier(FName InStat, EModifierType InType, float InValue, FName InSource = NAME_None)
		: Stat(InStat), Type(InType), Value(InValue), Source(InSource) {}
};
