// SPDX-FileCopyrightText: Distronode Corporation
//
// SPDX-License-Identifier: Apache-2.0

using DistrictAI.Core.Ffi;
using DistrictAI.ViewModels;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Automation;
using Microsoft.UI.Xaml.Controls;

namespace DistrictAI;

/// <summary>
/// The navigation pane, built from the core's <see cref="NavView"/>: its
/// entries, the Workspace group's heading, the account at the foot, the
/// inbox's unread badge, and the entry to highlight. Which entries there are
/// is the core's decision (an area is offered once it is built and the
/// member's role allows it); the pane only draws them.
/// </summary>
public sealed partial class MainWindow
{
    private readonly Dictionary<NavDestination, NavigationViewItem> _navItems = [];
    private readonly Dictionary<NavSection, (NavigationViewItemSeparator Line, NavigationViewItemHeader Heading)> _navHeadings = [];
    private readonly List<(NavSection Section, NavDestination Destination)> _navShape = [];
    private InfoBadge? _unreadBadge;

    /// <summary>
    /// Draws <paramref name="nav"/>. An entry keeps its item for as long as it
    /// is offered, so a snapshot that changes other entries (the Workspace
    /// group joins once the workspaces have loaded) leaves its focus, its
    /// animation and a press on its way to it alone.
    /// </summary>
    private void RenderNav(NavView nav, uint unread)
    {
        var shape = nav.Groups
            .SelectMany(group => group.Entries.Select(entry => (group.Section, entry.Destination)))
            .ToList();
        if (!shape.SequenceEqual(_navShape))
        {
            ArrangeNav(nav);
            _navShape.Clear();
            _navShape.AddRange(shape);
        }

        NavigationViewItem? selected = null;
        foreach (var entry in nav.Groups.SelectMany(group => group.Entries))
        {
            var item = _navItems[entry.Destination];
            item.Content = entry.Label;
            AutomationProperties.SetName(item, entry.AutomationName);
            if (entry.Selected)
            {
                selected = item;
            }
        }
        Nav.SelectedItem = selected;

        if (_unreadBadge is not null)
        {
            _unreadBadge.Value = (int)Math.Min(unread, int.MaxValue);
            _unreadBadge.Visibility = unread > 0 ? Visibility.Visible : Visibility.Collapsed;
        }
    }

    /// <summary>
    /// Puts the pane's items in place: the account group at its foot, the
    /// others in its menu, a group with a heading set apart by a line and its
    /// heading. Makes an item only for an entry that has none, and takes out
    /// those no longer offered; the others stay where they are. A press on an
    /// item that was taken out and made again reaches nothing.
    /// </summary>
    private void ArrangeNav(NavView nav)
    {
        List<object> menu = [];
        List<object> footer = [];
        foreach (var group in nav.Groups)
        {
            var items = group.Section == NavSection.Account ? footer : menu;
            if (group.Heading is { } heading)
            {
                if (!_navHeadings.TryGetValue(group.Section, out var made))
                {
                    made = (new NavigationViewItemSeparator(), new NavigationViewItemHeader());
                    _navHeadings[group.Section] = made;
                }
                made.Heading.Content = heading;
                if (items.Count > 0)
                {
                    items.Add(made.Line);
                }
                items.Add(made.Heading);
            }
            foreach (var entry in group.Entries)
            {
                if (!_navItems.TryGetValue(entry.Destination, out var item))
                {
                    item = MakeNavItem(entry);
                    _navItems[entry.Destination] = item;
                }
                items.Add(item);
            }
        }
        Display.Arrange(Nav.MenuItems, menu);
        Display.Arrange(Nav.FooterMenuItems, footer);

        foreach (var gone in _navItems.Keys.Except(nav.Groups.SelectMany(group => group.Entries).Select(entry => entry.Destination)).ToList())
        {
            _ = _navItems.Remove(gone);
            if (gone == NavDestination.Inbox)
            {
                _unreadBadge = null;
            }
        }
        foreach (var gone in _navHeadings.Keys.Except(nav.Groups.Select(group => group.Section)).ToList())
        {
            _ = _navHeadings.Remove(gone);
        }
    }

    /// <summary>The item for <paramref name="entry"/>, with the inbox's unread badge on the inbox's.</summary>
    private NavigationViewItem MakeNavItem(NavEntryView entry)
    {
        var item = new NavigationViewItem
        {
            Content = entry.Label,
            Icon = new FontIcon { Glyph = entry.Glyph },
            Tag = entry.Destination,
        };
        // "NavCalls": the same in every language, for the UI tests.
        AutomationProperties.SetAutomationId(item, $"Nav{entry.Destination}");
        if (entry.Destination == NavDestination.Inbox)
        {
            _unreadBadge = new InfoBadge { Visibility = Visibility.Collapsed };
            item.InfoBadge = _unreadBadge;
        }
        return item;
    }

    private void OnNavInvoked(NavigationView sender, NavigationViewItemInvokedEventArgs args)
    {
        if (args.InvokedItemContainer?.Tag is NavDestination destination)
        {
            _core.Send(new UiEvent.Navigate(destination));
        }
    }
}
