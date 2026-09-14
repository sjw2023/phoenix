#pragma once

#include "CoreMinimal.h"
#include "GameFramework/GameModeBase.h"
#include "PhoenixGameMode.generated.h"

/**
 * Root game mode for Phoenix. Set DefaultPawnClass / PlayerControllerClass here
 * (or, more commonly, in a Blueprint subclass BP_PhoenixGameMode created in the editor).
 */
UCLASS()
class PHOENIX_API APhoenixGameMode : public AGameModeBase
{
	GENERATED_BODY()

public:
	APhoenixGameMode();
};
