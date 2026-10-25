using System.Security.Cryptography;
using System.Text;
using System.Text.Json;

namespace Andromeda.FfxivApiGen;

/// Selection guard for the accepted callable freeze.  Routing work may replay
/// these rows, but it may not turn a replay into another coverage promotion.
internal static class FrozenRouting
{
    public const int FrozenCallableCount = 2_831;

    public static IReadOnlyList<MemberRecord> Select(IrDocument ir, IEnumerable<CoverageRecord> coverage)
    {
        HashSet<string> ids = coverage
            .Where(static row => row.Status == "callable-emitted")
            .Select(static row => row.Id)
            .ToHashSet(StringComparer.Ordinal);
        if (ids.Count != FrozenCallableCount)
            throw new InvalidOperationException($"frozen callable set contains {ids.Count} rows, expected {FrozenCallableCount}");

        List<MemberRecord> selected = ir.Members
            .Where(member => ids.Contains(member.Id))
            .OrderBy(static member => member.Id, StringComparer.Ordinal)
            .ToList();
        if (selected.Count != ids.Count || selected.Select(static member => member.Id).Distinct(StringComparer.Ordinal).Count() != ids.Count)
            throw new InvalidOperationException("frozen routing IDs do not match the selected IR");
        return selected;
    }

    public static string MarkerName(string memberId)
        => "Binding_" + Convert.ToHexString(SHA256.HashData(Encoding.UTF8.GetBytes(memberId))).ToLowerInvariant()[..12];

    public static string LogicalOverloadId(MemberRecord member) => member.Id;

    public static string CanonicalIdSetSha256(IEnumerable<string> ids)
    {
        string[] canonical = ids.OrderBy(static id => id, StringComparer.Ordinal).ToArray();
        byte[] serialized = JsonSerializer.SerializeToUtf8Bytes(canonical);
        return Convert.ToHexString(SHA256.HashData(serialized)).ToLowerInvariant();
    }
}
