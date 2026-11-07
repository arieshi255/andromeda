using System.Text.Json;

namespace Andromeda.FfxivApiGen;

internal static partial class CandidateBindingMetadataEmitter
{
    /// <summary>Compile the recovered source's own binding set, independently of the modern freeze.</summary>
    internal static void EmitRecovered(IrDocument ir, EmissionResult emission, string output, string irPath)
    {
        ValidateDestination(output, emission.RustRoot);
        if (ir.Capture.CompilerDiagnostics.Count != 0)
            throw new InvalidOperationException("recovered metadata requires an error-free source capture");
        var sources = ir.Sources.Where(source => source.Disposition == "compiled-api-input")
            .ToDictionary(source => source.Path, StringComparer.Ordinal);
        var types = ir.Types.ToDictionary(type => type.Id, StringComparer.Ordinal);
        var coverage = emission.Coverage.Members.ToDictionary(member => member.Id, StringComparer.Ordinal);
        var records = new List<CandidateBindingRecord>();
        foreach (MemberRecord member in ir.Members.Where(member => member.BindingKind != "none").OrderBy(member => member.Id, StringComparer.Ordinal))
        {
            if (member.Origin != "source" || !sources.TryGetValue(member.SourcePath, out SourceInventory? source) || source.Sha256 != member.SourceSha256)
                throw new InvalidOperationException("recovered binding is not bound to selected source: " + member.Id);
            if (!coverage.TryGetValue(member.Id, out CoverageRecord? row) || row.Status != "callable-emitted")
                throw new InvalidOperationException("recovered binding was not emitted: " + member.Id);
            if (member.BindingKind is not ("member" or "virtual" or "static-address"))
                throw new InvalidOperationException("unsupported recovered binding: " + member.Id);
            records.Add(BuildRecord(member, types[member.ContainingTypeId], types, ir.Members, row, false, false));
        }
        if (records.Count == 0) throw new InvalidOperationException("recovered source has no native bindings");
        string metadata = EmitRustMetadata(records);
        string hooks = HookBindingEmitter.EmitRecovered(records, emission.RustRoot);
        WriteRustIntegration(emission.RustRoot, metadata, hooks, "binding_metadata");
        File.WriteAllText(Path.Combine(output, "recovered-bindings.json"), JsonSerializer.Serialize(new {
            schemaVersion = 1, discriminator = "andromeda.recovered-native-bindings.v1",
            sourceSpecificationSha256 = Sha256(Path.Combine(output, "recovered-source-input.json")),
            irSha256 = Sha256(irPath), records
        }, JsonOptions) + "\n");
    }
}
