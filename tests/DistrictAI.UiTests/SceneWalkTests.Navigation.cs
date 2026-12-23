// SPDX-FileCopyrightText: Distronode Corporation
//
// SPDX-License-Identifier: Apache-2.0

using Xunit;
using static DistrictAI.UiTests.Walk;

namespace DistrictAI.UiTests;

/// <summary>
/// The navigation pane while the app starts: it shows its first entries at
/// once, and the Workspace group joins them when the workspaces have loaded.
/// </summary>
public sealed partial class SceneWalkTests
{
    /// <summary>
    /// An entry shown from the start is still the same control once the
    /// Workspace group has joined, so one press that was meant for it before
    /// opens its page after. Pressed once, never again.
    /// </summary>
    [Theory]
    [InlineData("en")]
    [InlineData("fr")]
    public void AnEntryShownWhileTheWorkspacesLoadStillOpensItsPage(string language)
    {
        RequireScriptedPackage();
        using var app = InstalledApp.Launch(Arguments(SceneArgument, language));
        var early = app.FindById("NavAccount", _startTimeout);
        // The race is the app's: on a fast start the group may be there already.
        var joinedLater = app.TryFindById("NavHq", onScreen: false) is null;
        InstalledApp.Log($"Account found {(joinedLater ? "before" : "after")} the Workspace group joined");
        _ = Heading(app, WorkspaceName, _startTimeout);

        var now = app.FindById("NavAccount", PageTimeout);
        Assert.Equal(early.Properties.RuntimeId.Value, now.Properties.RuntimeId.Value);
        Activate(early);
        _ = app.FindById("TwoStepButton", PageTimeout, onScreen: false);
        Assert.Null(Failure(app));
    }
}
