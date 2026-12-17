// Copyright (C) 2026 OceanBay contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
using System;
using System.IO;
using System.IO.Compression;
using System.Text;

namespace OceanBay {
internal static class StableFeedChecks {
    internal static void Run(string root) {
        if (UpdateKeys.Hybrid() == null || UpdateKeys.Trusted().Count != 0)
            throw new InvalidOperationException("expected the OceanBay hybrid public key only");
        byte[] bytes = Encoding.ASCII.GetBytes("test payload");
        foreach (string scenario in new[]{"valid","modified","missing","outside","duplicate","marker"}) {
            var m = new UpdateManifest { files = new System.Collections.Generic.List<UpdateFile>() };
            m.files.Add(new UpdateFile { path = "native/test", size = bytes.Length,
                sha256 = Files.Hash(new MemoryStream(bytes)) });
            string folder = Path.Combine(root,scenario);
            bool refused = false;
            using (var stream = new MemoryStream()) {
                using (var archive = new ZipArchive(stream,ZipArchiveMode.Create,true)) {
                    if (scenario != "marker") archive.CreateEntry("OceanBay/App/OceanBay.portable");
                    if (scenario != "missing") {
                        var body = (byte[])bytes.Clone();
                        if (scenario == "modified") body[0] ^= 1;
                        using (var file = archive.CreateEntry("OceanBay/App/native/test").Open()) file.Write(body,0,body.Length);
                    }
                    if (scenario == "outside") archive.CreateEntry("OceanBay/App/../PlayerData/test");
                    if (scenario == "duplicate") archive.CreateEntry("OceanBay/App/native/test");
                }
                stream.Position = 0;
                using (var archive = new ZipArchive(stream,ZipArchiveMode.Read))
                    try { StableFeed.Extract(archive,folder,m); }
                    catch (Problem ex) { if (ex.Message != "updatePackage") throw; refused = true; }
            }
            if (refused != (scenario != "valid")) throw new InvalidOperationException("stable ZIP: " + scenario);
            if (scenario == "valid") {
                string name = UpdateManifest.Local(m.files[0].path);
                StableFeed.VerifyFiles(folder,m,new[]{name});
                foreach (var names in new[]{new string[0],new[]{name,"extra"},new[]{name,name},new[]{name}}) {
                    if (names.Length == 1) File.WriteAllBytes(Path.Combine(folder,name),new byte[bytes.Length]);
                    try { StableFeed.VerifyFiles(folder,m,names); }
                    catch (Problem ex) { if (ex.Message == "updatePackage") continue; throw; }
                    throw new InvalidOperationException("staged payload change accepted");
                }
            }
        }
    }
}
}
