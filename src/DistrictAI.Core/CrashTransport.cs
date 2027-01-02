// SPDX-FileCopyrightText: Distronode Corporation
//
// SPDX-License-Identifier: Apache-2.0

namespace DistrictAI.Core;

/// <summary>
/// How a .NET crash report is sent: only to the address the app was built
/// with. The app's <c>CrashReporter</c> hands <see cref="CreateHandler"/> to
/// the Sentry SDK, which sends every report through the handler it returns.
/// The core's district-crash sends the Rust side's reports the same way.
/// </summary>
public static class CrashTransport
{
    /// <summary>
    /// A new handler that sends a report to the address it is given and does
    /// not follow a redirect. Everything else is the default the SDK would
    /// use: the system's certificates and proxy.
    /// </summary>
    public static HttpMessageHandler CreateHandler() => new HttpClientHandler { AllowAutoRedirect = false };
}
