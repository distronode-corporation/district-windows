// SPDX-FileCopyrightText: Distronode Corporation
//
// SPDX-License-Identifier: Apache-2.0

using System.Collections.ObjectModel;
using System.Globalization;
using DistrictAI.Core.Ffi;
using DistrictAI.L10n;

namespace DistrictAI.ViewModels;

/// <summary>The few things the pages format themselves; every other string arrives from the core ready to show.</summary>
internal static class Display
{
    /// <summary>The core's French grouping: a U+00A0 between groups of three, a hyphen-minus for a negative.</summary>
    private static readonly NumberFormatInfo _frenchNumbers = new()
    {
        NumberGroupSeparator = "\u00A0",
        NumberGroupSizes = [3],
        NegativeSign = "-",
        NumberNegativePattern = 1,
    };

    /// <summary>The words on a Report button for <paramref name="availability"/>, or empty when there is none.</summary>
    internal static string ReportLabel(ReportAvailability availability) => availability switch
    {
        ReportAvailability.InApp => S.CommonReport,
        ReportAvailability.OnWeb => S.CommonReportOnWeb,
        ReportAvailability.Hidden => string.Empty,
        // An availability a later core adds: no button until this build knows it.
        _ => string.Empty,
    };

    /// <summary>
    /// An ISO 8601 UTC time from the core, in this computer's time zone and the
    /// window's language: the time alone when it is today, the date otherwise.
    /// Empty for no time, or one this build cannot read.
    /// </summary>
    internal static string When(string? iso) => When(iso, DateTimeOffset.Now, S.Current);

    /// <summary><see cref="When(string?)"/> as of <paramref name="now"/>.</summary>
    internal static string When(string? iso, DateTimeOffset now) => When(iso, now, S.Current);

    /// <summary><see cref="When(string?)"/> as of <paramref name="now"/>, in <paramref name="locale"/>.</summary>
    internal static string When(string? iso, DateTimeOffset now, S.Locale locale)
    {
        if (string.IsNullOrEmpty(iso)
            || !DateTimeOffset.TryParse(iso, CultureInfo.InvariantCulture, DateTimeStyles.AssumeUniversal, out var at))
        {
            return string.Empty;
        }
        var local = at.ToLocalTime();
        return local.Date == now.ToLocalTime().Date ? Time(local, locale) : Date(local, locale);
    }

    /// <summary>
    /// A time of day. French writes it as the core does (district-l10n's
    /// <c>format::time</c>: <c>15 h 04</c>, <c>9 h</c>), whatever the regional
    /// format; English in the user's culture, as before. A French window on a
    /// computer set to a US format read <c>3:04 PM</c>.
    /// </summary>
    internal static string Time(DateTimeOffset local, S.Locale locale)
    {
        if (locale != S.Locale.FrCa)
        {
            return local.ToString("t", CultureInfo.CurrentCulture);
        }
        return local.Minute == 0
            ? string.Create(CultureInfo.InvariantCulture, $"{local.Hour} h")
            : string.Create(CultureInfo.InvariantCulture, $"{local.Hour} h {local.Minute:00}");
    }

    /// <summary>
    /// A date. French writes it as the core's short date does
    /// (<c>2026-03-04</c>), whatever the regional format; English in the
    /// user's culture, as before.
    /// </summary>
    internal static string Date(DateTimeOffset local, S.Locale locale) => locale == S.Locale.FrCa
        ? local.ToString("yyyy-MM-dd", CultureInfo.InvariantCulture)
        : local.ToString("d", CultureInfo.CurrentCulture);

    /// <summary>
    /// A whole number. French groups it as the core does (district-l10n's
    /// <c>format::integer</c>: <c>1 500</c>, a no-break space between groups),
    /// whatever the regional format; English in the user's culture, as before.
    /// </summary>
    internal static string Integer(long value, S.Locale locale) => locale == S.Locale.FrCa
        ? value.ToString("N0", _frenchNumbers)
        : value.ToString("N0", CultureInfo.CurrentCulture);

    /// <summary>A failure as one block of text: the message, and the regions line under it when there is one.</summary>
    internal static string Failure(FailureView? failure)
    {
        if (failure is null)
        {
            return string.Empty;
        }
        return string.IsNullOrEmpty(failure.RegionsLine)
            ? failure.Message
            : failure.Message + Environment.NewLine + failure.RegionsLine;
    }

    /// <summary>
    /// Makes <paramref name="target"/> equal <paramref name="source"/>, touching
    /// only the rows that changed, so a list keeps its scroll position and
    /// keyboard focus across the core's snapshots.
    /// </summary>
    internal static void Sync<T>(ObservableCollection<T> target, IReadOnlyList<T> source)
    {
        for (var i = 0; i < source.Count; i++)
        {
            if (i >= target.Count)
            {
                target.Add(source[i]);
            }
            else if (!EqualityComparer<T>.Default.Equals(target[i], source[i]))
            {
                target[i] = source[i];
            }
        }
        while (target.Count > source.Count)
        {
            target.RemoveAt(target.Count - 1);
        }
    }

    /// <summary>
    /// Makes <paramref name="target"/> hold the items of
    /// <paramref name="source"/> (each at most once) in that order, by taking
    /// out and putting in only the ones that come or go. An item both hold in
    /// the same order is never taken out, so a control stays the same control,
    /// on the screen and to a press on its way to it.
    /// </summary>
    internal static void Arrange<T>(IList<T> target, IReadOnlyList<T> source)
    {
        for (var i = target.Count - 1; i >= 0; i--)
        {
            if (!source.Contains(target[i]))
            {
                target.RemoveAt(i);
            }
        }
        for (var i = 0; i < source.Count; i++)
        {
            if (i < target.Count && EqualityComparer<T>.Default.Equals(target[i], source[i]))
            {
                continue;
            }
            if (target.IndexOf(source[i]) is var at and >= 0)
            {
                target.RemoveAt(at);
            }
            target.Insert(i, source[i]);
        }
    }
}
