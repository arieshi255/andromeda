namespace Andromeda.FfxivApiGen;

internal static class AbiProjection
{
    public static AbiProjectionContext For(
        IReadOnlyDictionary<string, TypeRecord> types,
        IReadOnlyDictionary<string, string> rustPaths,
        IReadOnlyDictionary<string, List<MemberRecord>> membersByOwner)
        => new(types, rustPaths, membersByOwner);
}
