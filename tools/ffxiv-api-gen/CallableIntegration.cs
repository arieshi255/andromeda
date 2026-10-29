using System.Text.RegularExpressions;

namespace Andromeda.FfxivApiGen;

/// <summary>
/// Single orchestration point for the callable lane. CallableEmitter.cs remains
/// owned by the callable writer; this bridge only supplies the structural type
/// lowerer and refuses descriptor-only success.
/// </summary>
internal static class CallableIntegration
{
    public static bool TryEmit(MemberRecord member, string ownerRustPath, Func<string, string, string?> lowerType, out string code, out string reason)
        => TryEmit(member, ownerRustPath, lowerType, out code, out reason, null);

    /// <summary>
    /// Callable integration with an IR-bound ABI projection.  The legacy
    /// overload above remains conservative; callers that have the owner/type
    /// maps from the selected IR must use this overload rather than guessing
    /// an aggregate ABI from its Rust spelling.
    /// </summary>
    public static bool TryEmit(MemberRecord member, string ownerRustPath, Func<string, string, string?> lowerType, AbiProjectionContext projection, out string code, out string reason)
        => TryEmit(member, ownerRustPath, lowerType, out code, out reason, projection);

    public static bool TryEmit(MemberRecord member, string ownerRustPath, Func<string, string, string?> lowerType, AbiProjectionContext projection, string bindingModule, out string code, out string reason)
        => TryEmit(member, ownerRustPath, lowerType, out code, out reason, projection, bindingModule);

    private static bool TryEmit(MemberRecord member, string ownerRustPath, Func<string, string, string?> lowerType, out string code, out string reason, AbiProjectionContext? projection, string bindingModule = "crate::native::binding_metadata")
    {
        code = "";
        try
        {
            code = CallableEmitter.Emit(member, ownerRustPath, lowerType, out string? rejection, abiProjection: projection, bindingModule: bindingModule) ?? "";
            // The standalone callable emitter predates the complete Rust
            // keyword set. Normalize source parameter names at this final
            // integration boundary without changing its owned generator.
            code = Regex.Replace(code, @"(?<![A-Za-z0-9_])macro(?![A-Za-z0-9_])", "r#macro", RegexOptions.CultureInvariant);
            reason = rejection ?? "";
            if (string.IsNullOrWhiteSpace(code)) { reason = reason.Length == 0 ? "callable-emitter-produced-no-code" : reason; return false; }
            return true;
        }
        catch (Exception exception)
        {
            reason = exception.Message;
            return false;
        }
    }
}
