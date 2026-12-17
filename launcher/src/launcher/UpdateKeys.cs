// Copyright (C) 2026 the Kelvaroq contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
using System;
using System.Collections.Generic;
using System.Text.RegularExpressions;

namespace OceanBay {
internal static class UpdateKeys {
    // No standalone Ed25519 release key. Production releases require both signatures.
    internal static readonly string[][] Published = new string[0][];

    internal static bool TestKeysForTests;
    internal static Dictionary<string,byte[]> Trusted() {
        var keys = new Dictionary<string,byte[]>(StringComparer.Ordinal);
        foreach (var pair in Published) Add(keys,pair[0],pair[1]);
        string test = Environment.GetEnvironmentVariable("OCEANBAY_UPDATE_TEST_KEY");
        if (test != null && TestKeysForTests) {
            var parts = test.Split(new[]{':'},2);
            if (parts.Length == 2) Add(keys,parts[0].Trim(),parts[1].Trim());
        }
        return keys;
    }

    internal const string HybridId = "pq1";
    internal const int HybridBytes = 32 + 1952;
    static readonly byte[] HybridDomain = System.Text.Encoding.ASCII.GetBytes("kvupd-pq1\0");
    internal static byte[] Hybrid() {
        string test = Environment.GetEnvironmentVariable("OCEANBAY_UPDATE_TEST_KEY_PQ1");
        if (test != null && TestKeysForTests) return Decode(test.Trim());
        using (var stream = typeof(UpdateKeys).Assembly.GetManifestResourceStream("release-key.txt")) {
            if (stream == null) return null;
            using (var reader = new System.IO.StreamReader(stream)) return Decode(reader.ReadToEnd().Trim());
        }
    }
    static byte[] Decode(string value) {
        try { var key = Convert.FromBase64String(value ?? ""); return key.Length == HybridBytes ? key : null; }
        catch (FormatException) { return null; }
    }
    internal static bool VerifyHybrid(byte[] key,byte[] payload,byte[] signature) {
        if (key == null || key.Length != HybridBytes || payload == null || signature == null || !PqNative.Available) return false;
        var ed = new byte[32]; var ml = new byte[1952];
        Buffer.BlockCopy(key,0,ed,0,32); Buffer.BlockCopy(key,32,ml,0,1952);
        var message = new byte[HybridDomain.Length + payload.Length];
        Buffer.BlockCopy(HybridDomain,0,message,0,HybridDomain.Length);
        Buffer.BlockCopy(payload,0,message,HybridDomain.Length,payload.Length);
        return PqNative.Verify(ed,ml,message,signature);
    }
    static void Add(Dictionary<string,byte[]> keys,string id,string value) {
        if (id == null || !Regex.IsMatch(id,@"\A[a-z0-9][a-z0-9-]{0,31}\z") || keys.ContainsKey(id)) return;
        try {
            var key = Convert.FromBase64String(value);
            if (key.Length == 32) keys[id] = key;
        } catch (FormatException) {}
    }
}
}
