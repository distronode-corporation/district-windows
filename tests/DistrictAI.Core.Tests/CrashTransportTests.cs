// SPDX-FileCopyrightText: Distronode Corporation
//
// SPDX-License-Identifier: Apache-2.0

using System.Net;
using System.Net.Sockets;
using System.Text;
using Xunit;

namespace DistrictAI.Core.Tests;

public sealed class CrashTransportTests
{
    /// <summary>
    /// A report goes to the address it was sent to and to no other, whatever
    /// that address answers: both servers are on this computer, and the second
    /// one is never connected to.
    /// </summary>
    [Theory]
    [InlineData(HttpStatusCode.Redirect)]
    [InlineData(HttpStatusCode.TemporaryRedirect)]
    [InlineData(HttpStatusCode.PermanentRedirect)]
    public async Task AReportGoesOnlyToTheAddressItWasSentTo(HttpStatusCode answer)
    {
        using var elsewhere = new TcpListener(IPAddress.Loopback, 0);
        elsewhere.Start();
        using var server = new TcpListener(IPAddress.Loopback, 0);
        server.Start();
        var answered = AnswerOnceAsync(server, answer, AddressOf(elsewhere));

        using var client = new HttpClient(CrashTransport.CreateHandler()) { Timeout = TimeSpan.FromSeconds(10) };
        using var report = new StringContent("a report");
        using var response = await client.PostAsync(AddressOf(server), report, TestContext.Current.CancellationToken);

        Assert.Equal(answer, response.StatusCode);
        Assert.Equal("a report", await answered);
        Assert.False(elsewhere.Pending(), "the report was sent to a second address");
    }

    private static Uri AddressOf(TcpListener listener) =>
        new($"http://127.0.0.1:{((IPEndPoint)listener.LocalEndpoint).Port}/api/42/envelope/");

    // Takes one request, answers it with a redirect to location, and returns
    // the request's body.
    private static async Task<string> AnswerOnceAsync(TcpListener listener, HttpStatusCode answer, Uri location)
    {
        using var connection = await listener.AcceptTcpClientAsync(TestContext.Current.CancellationToken);
        await using var stream = connection.GetStream();
        using var reader = new StreamReader(stream, Encoding.ASCII);
        var length = 0;
        while (await reader.ReadLineAsync(TestContext.Current.CancellationToken) is { Length: > 0 } header)
        {
            if (header.StartsWith("Content-Length:", StringComparison.OrdinalIgnoreCase))
            {
                length = int.Parse(header["Content-Length:".Length..], System.Globalization.CultureInfo.InvariantCulture);
            }
        }
        var body = new char[length];
        _ = await reader.ReadBlockAsync(body, TestContext.Current.CancellationToken);
        var head = $"HTTP/1.1 {(int)answer} Elsewhere\r\nLocation: {location}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
        await stream.WriteAsync(Encoding.ASCII.GetBytes(head), TestContext.Current.CancellationToken);
        return new string(body);
    }
}
