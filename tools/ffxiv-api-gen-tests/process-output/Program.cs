using System.Diagnostics;
using Andromeda.FfxivApiGen;

namespace ProcessOutputTests;

internal static class Program
{
    private const int MinimumBytes = 1024 * 1024;
    private const int ExpectedExitCode = 23;

    private static async Task<int> Main(string[] args)
    {
        if (args.Length != 2) throw new ArgumentException("usage: ProcessOutputTests <fixture> <output-directory>");
        string fixture = Path.GetFullPath(args[0]);
        string output = Path.GetFullPath(args[1]);
        Directory.CreateDirectory(output);

        bool sequentialTimedOut = await SequentialReadTimesOut(fixture);
        if (!sequentialTimedOut) throw new InvalidOperationException("sequential stdout-then-stderr read unexpectedly completed");

        ProcessOutputResult result = await ProcessOutput.RunAsync(StartFixture(fixture), TimeSpan.FromSeconds(10));
        if (result.ExitCode != ExpectedExitCode) throw new InvalidOperationException($"expected exit {ExpectedExitCode}, got {result.ExitCode}");
        if (result.StandardOutput.Length <= MinimumBytes || result.StandardError.Length <= MinimumBytes)
            throw new InvalidOperationException($"short captured output: stdout={result.StandardOutput.Length} stderr={result.StandardError.Length}");

        File.WriteAllText(Path.Combine(output, "result.log"),
            $"sequential_timeout=true\nconcurrent_exit={result.ExitCode}\nstdout_chars={result.StandardOutput.Length}\nstderr_chars={result.StandardError.Length}\n");
        Console.WriteLine($"process-output regression: sequential timeout; concurrent drained stdout={result.StandardOutput.Length} stderr={result.StandardError.Length}; exit={result.ExitCode}");
        return 0;
    }

    private static ProcessStartInfo StartFixture(string fixture)
    {
        var startInfo = new ProcessStartInfo("bash")
        {
            RedirectStandardOutput = true,
            RedirectStandardError = true,
            UseShellExecute = false,
        };
        startInfo.ArgumentList.Add(fixture);
        return startInfo;
    }

    private static async Task<bool> SequentialReadTimesOut(string fixture)
    {
        using Process process = Process.Start(StartFixture(fixture)) ?? throw new InvalidOperationException("failed to start sequential fixture");
        Task<string> stdout = process.StandardOutput.ReadToEndAsync();
        try
        {
            await stdout.WaitAsync(TimeSpan.FromSeconds(2));
            return false;
        }
        catch (TimeoutException)
        {
            // This is intentionally the broken ordering. Only this test-owned process is terminated.
            if (!process.HasExited) process.Kill(entireProcessTree: true);
            await process.WaitForExitAsync().WaitAsync(TimeSpan.FromSeconds(5));
            return true;
        }
    }
}
