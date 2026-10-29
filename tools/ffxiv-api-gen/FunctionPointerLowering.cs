namespace Andromeda.FfxivApiGen;

/// Lowers extracted unmanaged function-pointer shapes to typed nullable Win64
/// callbacks. This parser is deliberately recursive: generic commas and
/// nested callback commas are never treated as flat argument separators.
///
/// The returned type is ABI-only. It does not retain callback code, userdata,
/// a backing module, or any Rust lifetime, and it does not provide automatic
/// registration, unregistration, quiescence, or release ordering. Callers
/// must keep all of those obligations valid for every later native use,
/// including uses after a registration call has returned; callback code must
/// not unwind across the native ABI.
internal static class FunctionPointerLowering
{
    public static string? Lower(string display, string shape, Func<string, string, string?> lowerType, out string? rejection, AbiProjectionContext? abiProjection = null)
    {
        rejection = null;
        if (!TryParseDisplay(display, out List<string> displayArguments, out rejection)) return null;
        if (!TryParseShape(shape, out ShapeFunction? parsed, out rejection)) return null;
        ShapeFunction function = parsed!;
        if (displayArguments.Count != function.Parameters.Count + 1)
        {
            rejection = "function-pointer-display-shape-arity-mismatch";
            return null;
        }

        var parameters = new List<string>(function.Parameters.Count);
        for (int index = 0; index < function.Parameters.Count; index++)
        {
            ShapeParameter parameter = function.Parameters[index];
            if (!TryLowerType(RemoveRefModifier(displayArguments[index]), parameter.Shape, lowerType, out string lowered, out rejection))
            {
                rejection = $"function-pointer-parameter-{index}-type-rejected:{rejection}";
                return null;
            }
            lowered = parameter.RefKind.ToLowerInvariant() switch
            {
                "none" => lowered,
                "ref" or "out" => "*mut " + lowered,
                "in" => "*const " + lowered,
                _ => ""
            };
            if (lowered.Length == 0)
            {
                rejection = $"function-pointer-parameter-{index}-ref-kind-rejected:{parameter.RefKind}";
                return null;
            }
            if (abiProjection is not null && parameter.RefKind.Equals("none", StringComparison.OrdinalIgnoreCase))
            {
                if (!abiProjection.TryParameter(RemoveRefModifier(displayArguments[index]), parameter.Shape, lowered, false, out AbiValueProjection projected, out rejection))
                {
                    rejection = $"function-pointer-parameter-{index}-abi-projection-rejected:{rejection}";
                    return null;
                }
                lowered = projected.AbiType;
            }
            parameters.Add(lowered);
        }

        if (!TryLowerType(displayArguments[^1], function.ReturnShape, lowerType, out string returnType, out rejection))
        {
            rejection = $"function-pointer-return-type-rejected:{rejection}";
            return null;
        }
        if (abiProjection is not null && !IsVoid(displayArguments[^1]))
        {
            if (!abiProjection.TryReturn(displayArguments[^1], function.ReturnShape, returnType, false, out AbiValueProjection projectedReturn, out rejection))
            {
                rejection = "function-pointer-return-abi-projection-rejected:" + rejection;
                return null;
            }
            if (projectedReturn.PassKind == AbiPassKind.Indirect)
            {
                parameters.Insert(0, "*mut " + returnType);
                returnType = "()";
            }
            else
                returnType = projectedReturn.AbiType;
        }
        return $"core::option::Option<unsafe extern \"win64\" fn({string.Join(", ", parameters)}) -> {returnType}>";
    }

    private static bool TryLowerType(string display, string shape, Func<string, string, string?> lowerType, out string lowered, out string? rejection)
    {
        lowered = "";
        rejection = null;
        if (shape.StartsWith("function-pointer(", StringComparison.Ordinal))
        {
            lowered = Lower(display, shape, lowerType, out rejection) ?? "";
            return lowered.Length != 0;
        }
        if (IsVoid(display) && IsVoid(shape)) { lowered = "()"; return true; }
        try { lowered = lowerType(display, shape) ?? ""; }
        catch (Exception exception)
        {
            rejection = "lowerer-threw:" + exception.GetType().Name;
            return false;
        }
        if (lowered.Length == 0) { rejection = "lowerer-returned-empty"; return false; }
        return true;
    }

    private static bool TryParseShape(string shape, out ShapeFunction? function, out string? rejection)
    {
        function = null;
        rejection = null;
        const string prefix = "function-pointer(";
        if (!shape.StartsWith(prefix, StringComparison.Ordinal))
        {
            rejection = "function-pointer-shape-required";
            return false;
        }
        int close = MatchingDelimiter(shape, prefix.Length - 1, '(', ')');
        if (close < 0 || shape.Length < close + 3 || !string.Equals(shape.Substring(close + 1, 2), "->", StringComparison.Ordinal))
        {
            rejection = "function-pointer-shape-malformed";
            return false;
        }
        string body = shape[prefix.Length..close];
        if (!Balanced(body))
        {
            rejection = "function-pointer-shape-unbalanced";
            return false;
        }
        int separator = TopLevelIndex(body, ';');
        if (separator < 0 || TopLevelIndex(body[(separator + 1)..], ';') >= 0)
        {
            rejection = "function-pointer-shape-convention-missing";
            return false;
        }
        string convention = body[..separator].Trim();
        if (!string.Equals(convention, "Unmanaged", StringComparison.Ordinal))
        {
            rejection = convention.Contains("managed", StringComparison.OrdinalIgnoreCase)
                ? "managed-function-pointer-convention-rejected"
                : "function-pointer-convention-not-win64:" + convention;
            return false;
        }
        List<string> parameterTokens = SplitTopLevel(body[(separator + 1)..], ',');
        if (parameterTokens.Count == 1 && parameterTokens[0].Length == 0) parameterTokens.Clear();
        var parameters = new List<ShapeParameter>(parameterTokens.Count);
        foreach (string token in parameterTokens)
        {
            int colon = TopLevelIndex(token, ':');
            if (colon <= 0 || colon == token.Length - 1)
            {
                rejection = "function-pointer-parameter-shape-malformed";
                return false;
            }
            parameters.Add(new ShapeParameter(token[..colon].Trim(), token[(colon + 1)..].Trim()));
        }
        string returnShape = shape[(close + 3)..].Trim();
        if (returnShape.Length == 0 || !Balanced(returnShape))
        {
            rejection = "function-pointer-return-shape-malformed";
            return false;
        }
        function = new ShapeFunction(parameters, returnShape);
        return true;
    }

    private static bool TryParseDisplay(string display, out List<string> arguments, out string? rejection)
    {
        arguments = [];
        rejection = null;
        string value = display.Trim();
        const string marker = "delegate*";
        if (!value.StartsWith(marker, StringComparison.Ordinal))
        {
            rejection = "function-pointer-display-required";
            return false;
        }
        int open = value.IndexOf('<', marker.Length);
        if (open < 0)
        {
            rejection = "function-pointer-display-generic-list-missing";
            return false;
        }
        int close = MatchingDelimiter(value, open, '<', '>');
        if (close < 0 || close != value.Length - 1)
        {
            rejection = "function-pointer-display-malformed";
            return false;
        }
        string convention = value[marker.Length..open].Trim();
        if (!string.Equals(convention, "unmanaged", StringComparison.Ordinal))
        {
            rejection = convention.Contains("managed", StringComparison.OrdinalIgnoreCase)
                ? "managed-function-pointer-convention-rejected"
                : "function-pointer-convention-not-win64:" + convention;
            return false;
        }
        arguments = SplitTopLevel(value[(open + 1)..close], ',');
        if (!Balanced(value[(open + 1)..close]))
        {
            rejection = "function-pointer-display-unbalanced";
            return false;
        }
        if (arguments.Count == 1 && arguments[0].Length == 0)
        {
            rejection = "function-pointer-return-type-missing";
            return false;
        }
        return true;
    }

    private static List<string> SplitTopLevel(string value, char separator)
    {
        var result = new List<string>();
        var stack = new Stack<char>();
        int start = 0;
        for (int index = 0; index < value.Length; index++)
        {
            char current = value[index];
            if (Opening(current)) stack.Push(current);
            else if (Closing(current) && stack.Count != 0 && Matches(stack.Peek(), current)) stack.Pop();
            else if (current == separator && stack.Count == 0)
            {
                result.Add(value[start..index].Trim());
                start = index + 1;
            }
        }
        result.Add(value[start..].Trim());
        return result;
    }

    private static int TopLevelIndex(string value, char wanted)
    {
        var stack = new Stack<char>();
        for (int index = 0; index < value.Length; index++)
        {
            char current = value[index];
            if (Opening(current)) stack.Push(current);
            else if (Closing(current) && stack.Count != 0 && Matches(stack.Peek(), current)) stack.Pop();
            else if (current == wanted && stack.Count == 0) return index;
        }
        return -1;
    }

    private static int MatchingDelimiter(string value, int open, char opening, char closing)
    {
        int depth = 0;
        for (int index = open; index < value.Length; index++)
        {
            if (value[index] == opening) depth++;
            else if (value[index] == closing && --depth == 0) return index;
        }
        return -1;
    }

    private static bool Balanced(string value)
    {
        var stack = new Stack<char>();
        foreach (char current in value)
        {
            if (Opening(current)) stack.Push(current);
            else if (Closing(current) && (stack.Count == 0 || !Matches(stack.Pop(), current))) return false;
        }
        return stack.Count == 0;
    }

    private static bool Opening(char value) => value is '(' or '<' or '[' or '{';
    private static bool Closing(char value) => value is ')' or '>' or ']' or '}';
    private static bool Matches(char opening, char closing) => (opening, closing) is ('(', ')') or ('<', '>') or ('[', ']') or ('{', '}');
    private static bool IsVoid(string value) => value.Replace("global::", "", StringComparison.Ordinal) is "void" or "System.Void";
    private static string RemoveRefModifier(string value)
    {
        string trimmed = value.TrimStart();
        foreach (string modifier in new[] { "ref ", "in ", "out " })
            if (trimmed.StartsWith(modifier, StringComparison.Ordinal)) return trimmed[modifier.Length..].TrimStart();
        return value;
    }

    private sealed record ShapeFunction(IReadOnlyList<ShapeParameter> Parameters, string ReturnShape);
    private sealed record ShapeParameter(string RefKind, string Shape);
}
