using System.Diagnostics;

namespace Andromeda.FfxivApiGen;

public sealed class ProcessOutputResult
{
    public ProcessOutputResult(int exitCode, string standardOutput, string standardError)
    {
        ExitCode = exitCode;
        StandardOutput = standardOutput;
        StandardError = standardError;
    }

    public int ExitCode { get; }
    public string StandardOutput { get; }
    public string StandardError { get; }
}

public static class ProcessOutput
{
    public static ProcessOutputResult Run(ProcessStartInfo startInfo, TimeSpan timeout) =>
        RunAsync(startInfo, timeout).GetAwaiter().GetResult();

    public static async Task<ProcessOutputResult> RunAsync(ProcessStartInfo startInfo, TimeSpan timeout)
    {
        using Process process = Process.Start(startInfo) ?? throw new InvalidOperationException("failed to start child process");
        Task<string> standardOutput = process.StandardOutput.ReadToEndAsync();
        Task<string> standardError = process.StandardError.ReadToEndAsync();
        Task processExit = process.WaitForExitAsync();

        try
        {
            await processExit.WaitAsync(timeout).ConfigureAwait(false);
        }
        catch (TimeoutException timeoutException)
        {
            Exception? killException = null;
            try
            {
                if (!process.HasExited) process.Kill(entireProcessTree: true);
            }
            catch (Exception exception)
            {
                killException = exception;
            }

            try
            {
                await Task.WhenAll(processExit, standardOutput, standardError).WaitAsync(TimeSpan.FromSeconds(5)).ConfigureAwait(false);
            }
            catch (Exception)
            {
                // Preserve the bounded timeout result. The process was already requested to stop.
            }

            throw new TimeoutException($"child process exceeded timeout {timeout}", killException ?? timeoutException);
        }

        await Task.WhenAll(standardOutput, standardError).ConfigureAwait(false);
        return new ProcessOutputResult(process.ExitCode, standardOutput.Result, standardError.Result);
    }
}
