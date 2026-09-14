using UnrealBuildTool;
using System.Collections.Generic;

public class PhoenixEditorTarget : TargetRules
{
	public PhoenixEditorTarget(TargetInfo Target) : base(Target)
	{
		Type = TargetType.Editor;
		DefaultBuildSettings = BuildSettingsVersion.V5;
		IncludeOrderVersion = EngineIncludeOrderVersion.Latest;
		ExtraModuleNames.Add("Phoenix");
	}
}
