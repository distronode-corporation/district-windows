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
    /// The scene whose workspaces load only once the two-step verification
    /// screen has been opened (scripted.rs, Scene::LateWorkspaces).
    /// </summary>
    public const string LateWorkspacesArgument = "--district-scripted-scene=signed-in-late-workspaces";

    /// <summary>
    /// The entries shown from the start are still the same controls once the
    /// Workspace group has joined them, so a press meant for one before opens
    /// its page after. Account is also pressed before that, to let the workspaces
    /// load; once the group is there, each entry is pressed once, never again.
    /// </summary>
    [Theory]
    [InlineData("en")]
    [InlineData("fr")]
    public void AnEntryShownBeforeTheWorkspacesLoadStillOpensItsPage(string language)
    {
        RequireScriptedPackage();
        using var app = InstalledApp.Launch(Arguments(LateWorkspacesArgument, language));
        var account = app.FindById("NavAccount", _startTimeout);
        var overview = app.FindById("NavOverview", PageTimeout);
        Assert.Null(app.TryFindById("NavHq", onScreen: false));

        // Two-step verification lets the workspaces load.
        Activate(account);
        Press(app.FindById("TwoStepButton", PageTimeout, onScreen: false));
        _ = app.FindById("NavHq", PageTimeout, onScreen: false);

        Assert.Equal(account.Properties.RuntimeId.Value, app.FindById("NavAccount", PageTimeout).Properties.RuntimeId.Value);
        Assert.Equal(overview.Properties.RuntimeId.Value, app.FindById("NavOverview", PageTimeout).Properties.RuntimeId.Value);
        Activate(overview);
        _ = Heading(app, WorkspaceName, PageTimeout);
        Activate(account);
        _ = app.FindById("TwoStepButton", PageTimeout, onScreen: false);
        Assert.Null(Failure(app));
    }
}
