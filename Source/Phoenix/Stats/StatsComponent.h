#pragma once

#include "CoreMinimal.h"
#include "Components/ActorComponent.h"
#include "Stats/StatTypes.h"
#include "StatsComponent.generated.h"

DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnStatsChanged);

/**
 * The "spine": base values + modifiers -> final computed stats.
 * Items / passives / buffs ADD modifiers here; nothing writes numbers any other way.
 *
 * POE math:  final = (base + sum(FLAT)) * (1 + sum(INCREASED)) * product(1 + each MORE)
 *
 * Attach one UStatsComponent to any actor that has numbers (player, enemy, boss).
 * This is the Unreal port of the Godot Stats.gd spine. For a fully engine-native
 * alternative see the note on the Gameplay Ability System in Phoenix Architecture.
 */
UCLASS(ClassGroup = (Phoenix), meta = (BlueprintSpawnableComponent))
class PHOENIX_API UStatsComponent : public UActorComponent
{
	GENERATED_BODY()

public:
	UStatsComponent();

	/** Broadcast whenever a base value or modifier changes. UI / derived systems listen here. */
	UPROPERTY(BlueprintAssignable, Category = "Stats")
	FOnStatsChanged OnStatsChanged;

	UFUNCTION(BlueprintCallable, Category = "Stats")
	void SetBase(FName Stat, float Value);

	UFUNCTION(BlueprintCallable, Category = "Stats")
	float GetBase(FName Stat) const;

	UFUNCTION(BlueprintCallable, Category = "Stats")
	void AddModifier(const FStatModifier& Mod);

	/** Add several modifiers at once (one recompute). */
	UFUNCTION(BlueprintCallable, Category = "Stats")
	void AddModifiers(const TArray<FStatModifier>& InMods);

	/** Remove every modifier granted by a given source (e.g. on unequip / respec). */
	UFUNCTION(BlueprintCallable, Category = "Stats")
	void RemoveModifiersFromSource(FName Source);

	/** Final computed value for a stat (recomputes lazily if dirty). */
	UFUNCTION(BlueprintCallable, Category = "Stats")
	float GetValue(FName Stat);

private:
	UPROPERTY()
	TMap<FName, float> Base;

	UPROPERTY()
	TArray<FStatModifier> Mods;

	// Derived cache — not UPROPERTY; rebuilt from Base + Mods on demand.
	TMap<FName, float> Cache;
	bool bDirty = true;

	void MarkDirty();
	void Recompute();
	float ComputeStat(FName Stat) const;
};
