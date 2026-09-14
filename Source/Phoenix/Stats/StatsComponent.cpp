#include "Stats/StatsComponent.h"

UStatsComponent::UStatsComponent()
{
	// Pure data aggregation — no per-frame work needed.
	PrimaryComponentTick.bCanEverTick = false;
}

void UStatsComponent::SetBase(FName Stat, float Value)
{
	Base.Add(Stat, Value);
	MarkDirty();
}

float UStatsComponent::GetBase(FName Stat) const
{
	const float* Found = Base.Find(Stat);
	return Found ? *Found : 0.0f;
}

void UStatsComponent::AddModifier(const FStatModifier& Mod)
{
	Mods.Add(Mod);
	MarkDirty();
}

void UStatsComponent::AddModifiers(const TArray<FStatModifier>& InMods)
{
	Mods.Append(InMods);
	MarkDirty();
}

void UStatsComponent::RemoveModifiersFromSource(FName Source)
{
	Mods.RemoveAll([Source](const FStatModifier& M) { return M.Source == Source; });
	MarkDirty();
}

float UStatsComponent::GetValue(FName Stat)
{
	if (bDirty)
	{
		Recompute();
	}
	const float* Found = Cache.Find(Stat);
	return Found ? *Found : GetBase(Stat);
}

void UStatsComponent::MarkDirty()
{
	bDirty = true;
	OnStatsChanged.Broadcast();
}

void UStatsComponent::Recompute()
{
	Cache.Reset();

	// Union of every stat name that appears in a base value or a modifier.
	TSet<FName> Names;
	for (const TPair<FName, float>& Pair : Base)
	{
		Names.Add(Pair.Key);
	}
	for (const FStatModifier& M : Mods)
	{
		Names.Add(M.Stat);
	}

	for (const FName& Stat : Names)
	{
		Cache.Add(Stat, ComputeStat(Stat));
	}

	bDirty = false;
}

float UStatsComponent::ComputeStat(FName Stat) const
{
	float Flat = GetBase(Stat);
	float Increased = 0.0f;
	float MoreMult = 1.0f;

	for (const FStatModifier& M : Mods)
	{
		if (M.Stat != Stat)
		{
			continue;
		}
		switch (M.Type)
		{
		case EModifierType::Flat:
			Flat += M.Value;
			break;
		case EModifierType::Increased:
			Increased += M.Value;
			break;
		case EModifierType::More:
			MoreMult *= (1.0f + M.Value);
			break;
		}
	}

	return Flat * (1.0f + Increased) * MoreMult;
}
