using System.Text;

namespace Andromeda.FfxivApiGen;

internal static partial class HookBindingEmitter
{
    // Reuse the generated wrapper's signed and typed carriers. ABI widths alone
    // cannot distinguish i32 from u32 or recover a pointer's source type.
    internal static string EmitRecovered(IReadOnlyList<CandidateBindingRecord> records, string rustRoot)
    {
        var wrappers = ReadWrapperSources(Path.Combine(rustRoot, "src"));
        var output = new StringBuilder("//! Recovered hook types from the same emitted wrappers.\n#![allow(non_camel_case_types, dead_code)]\n\n");
        foreach (CandidateBindingRecord record in records.Where(record => record.BindingKind != "static-address"))
        {
            string method = CallableSnake(record.MemberName) + "_" + Repository.Sha(record.Id)[..10];
            if (!wrappers.TryGetValue((record.OwnerRustPath, method, record.Marker), out HookWrapperSignature? wrapper))
                throw new InvalidOperationException("recovered hook has no matching generated wrapper: " + record.Id);
            if (wrapper.Parameters.Count != record.Abi.Arguments.Count)
                throw new InvalidOperationException("recovered hook argument count mismatch: " + record.Id);
            for (int i = 0; i < wrapper.Parameters.Count; ++i)
                ValidateCarrier(new FrozenValue { Kind = record.Abi.Arguments[i].Kind, Width = record.Abi.Arguments[i].Width }, wrapper.Parameters[i], record.Id, "argument " + i);
            ValidateCarrier(new FrozenValue { Kind = record.Abi.Result.Kind, Width = record.Abi.Result.Width }, wrapper.ReturnType, record.Id, "result");
            var parameters = new List<string>();
            if (record.Abi.Receiver == "first-argument") parameters.Add("*mut " + wrapper.Owner);
            else if (record.Abi.Receiver != "none") throw new InvalidOperationException("unproven recovered receiver: " + record.Id);
            parameters.AddRange(wrapper.Parameters);
            output.AppendLine(WindowsCfg);
            output.AppendLine($"pub type {record.Marker}Fn = unsafe extern \"win64\" fn({string.Join(", ", parameters)}) -> {wrapper.ReturnType};");
            output.AppendLine(WindowsCfg);
            output.AppendLine($"unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::{record.Marker} {{ type Function = {record.Marker}Fn; }}");
        }
        return output.ToString();
    }
}
