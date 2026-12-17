// Copyright (C) 2026 OceanBay contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
using System;
using System.Diagnostics;
using System.Globalization;
using System.IO;
using System.IO.Compression;
using System.Linq;
using System.Text;
using System.Text.RegularExpressions;
using System.Threading.Tasks;

namespace OceanBay {
internal static class StableFeed {
    static void Fetch(string tag,string asset,long limit,Stream output) {
        if ((tag != "latest" && Release.Number(tag) == null) ||
            !Regex.IsMatch(asset,@"\A[A-Za-z0-9][A-Za-z0-9_.-]{0,199}\z") || asset.Contains(".."))
            throw new Problem("updatePackage");
        var start = new ProcessStartInfo(Path.Combine(Product.Base,"oceanbay-cli.exe"),
            "release-fetch " + tag + " " + asset) {
            UseShellExecute = false, CreateNoWindow = true, RedirectStandardOutput = true,
            WorkingDirectory = Product.Base
        };
        using (var child = Process.Start(start)) {
            try {
                var bytes = new byte[65536];
                var input = child.StandardOutput.BaseStream;
                int count;
                while ((count = input.Read(bytes,0,bytes.Length)) > 0) {
                    if ((limit -= count) < 0) throw new Problem("updatePackage");
                    output.Write(bytes,0,count);
                }
                if (!child.WaitForExit(5000) || child.ExitCode != 0) throw new Problem("feedUnavailable");
            } finally { if (!child.HasExited) child.Kill(); }
        }
    }
    internal static string Read(string tag) {
        using (var buffer = new MemoryStream()) {
            Fetch(tag,"stable.json",4 << 20,buffer);
            return new UTF8Encoding(false,true).GetString(buffer.ToArray());
        }
    }
    internal static bool Suppressed(UpdateStore store,UpdateManifest manifest) {
        var last = store.Load();
        string left = KeptVersion.Left(store,Product.Version);
        if (last != null && (last.state == "rolledback" || last.state == "reported") &&
            Release.Number(last.tag) >= Release.Number(manifest.Tag)) return true;
        return left != null && ReleaseNumber.Parse(left) >= Release.Number(manifest.Tag);
    }
    internal static void Extract(ZipArchive archive,string stage,UpdateManifest manifest) {
        var expected = manifest.files.ToDictionary(f => f.path,Files.Names);
        const string prefix = "OceanBay/App/";
        bool marker = false;
        foreach (var entry in archive.Entries) {
            if (!entry.FullName.StartsWith(prefix,StringComparison.Ordinal)) throw new Problem("updatePackage");
            string name = entry.FullName.Substring(prefix.Length);
            if (name == "OceanBay.portable" && !marker) { marker = true; continue; }
            UpdateFile item;
            if (!UpdateManifest.SafePath(name) || !expected.TryGetValue(name,out item) ||
                entry.Length != item.size || !expected.Remove(name)) throw new Problem("updatePackage");
            string file = Path.Combine(stage,UpdateManifest.Local(name));
            Files.NoLinks(file);
            Directory.CreateDirectory(Path.GetDirectoryName(file));
            using (var input = entry.Open()) using (var output = File.Open(file,FileMode.CreateNew,FileAccess.Write)) {
                var buffer = new byte[65536];
                long left = item.size;
                int n;
                while ((n = input.Read(buffer,0,buffer.Length)) > 0) {
                    if ((left -= n) < 0) throw new Problem("updatePackage");
                    output.Write(buffer,0,n);
                }
                if (left != 0) throw new Problem("updatePackage");
            }
            if (Updater.HashFile(file) != item.sha256) throw new Problem("updatePackage");
        }
        if (!marker || expected.Count != 0) throw new Problem("updatePackage");
    }
    internal static UpdateManifest VerifyPlan(UpdateStore store,UpdateRecord record) {
        string path = Path.Combine(store.Folder(record.tag),KeptVersion.StagedName);
        Files.NoLinks(path);
        var next = UpdateManifest.OpenStable(File.ReadAllText(path,Encoding.UTF8));
        var current = UpdateManifest.OpenStable(KeptVersion.Channel(KeptVersion.InstalledPath(store),Product.Version));
        if (record.from != Product.Version || record.tag != next.Tag ||
            !(Release.Number(next.Tag) > ReleaseNumber.Current) || next.sequence <= current.sequence)
            throw new Problem("updateUntrusted");
        record.removed = current.files.Select(f => UpdateManifest.Local(f.path))
            .Except(next.files.Select(f => UpdateManifest.Local(f.path)),Files.Names).ToList();
        return next;
    }
    internal static void VerifyFiles(string root,UpdateManifest manifest,string[] names,string unchangedRoot = null) {
        var expected = manifest.files.ToDictionary(f => UpdateManifest.Local(f.path),Files.Names);
        foreach (string name in names) {
            UpdateFile item;
            if (!expected.TryGetValue(name,out item) || !expected.Remove(name)) throw new Problem("updatePackage");
            string path = Path.Combine(root,name);
            Files.NoLinks(path);
            if (new FileInfo(path).Length != item.size || Updater.HashFile(path) != item.sha256)
                throw new Problem("updatePackage");
        }
        if (expected.Count == 0) return;
        if (unchangedRoot == null) throw new Problem("updatePackage");
        foreach (var pair in expected) {
            string path = Path.Combine(unchangedRoot,pair.Key);
            Files.NoLinks(path);
            if (!File.Exists(path) || new FileInfo(path).Length != pair.Value.size ||
                Updater.HashFile(path) != pair.Value.sha256) throw new Problem("updatePackage");
        }
    }
    internal static void Stage(UpdateStore store,string signed) {
        var manifest = UpdateManifest.OpenStable(signed);
        if (!(Release.Number(manifest.Tag) > ReleaseNumber.Current) || !Updater.Writable(store.Install))
            throw new Problem("updatePackage");
        string installed = KeptVersion.Channel(KeptVersion.InstalledPath(store),Product.Version);
        if (installed == null) {
            installed = Read("v" + Product.Version);
            if (UpdateManifest.OpenStable(installed).version != Product.Version) throw new Problem("updateUntrusted");
            KeptVersion.Remember(store,installed,Product.Version);
            if (KeptVersion.Channel(KeptVersion.InstalledPath(store),Product.Version) == null)
                throw new Problem("updateUntrusted");
        }
        if (UpdateManifest.OpenStable(installed).sequence >= manifest.sequence) throw new Problem("updateUntrusted");
        string folder = store.Folder(manifest.Tag);
        Files.NoLinks(folder);
        Directory.CreateDirectory(folder);
        string temp = Files.Unique(folder);
        string stage = Path.Combine(folder,"staged");
        try {
            using (var file = File.Open(temp,FileMode.CreateNew,FileAccess.Write))
                Fetch(manifest.Tag,manifest.package.path,manifest.package.size,file);
            if (new FileInfo(temp).Length != manifest.package.size || Updater.HashFile(temp) != manifest.package.sha256)
                throw new Problem("updatePackage");
            store.Begin(manifest.Tag);
            if (Directory.Exists(stage)) Files.RemoveTree(stage);
            Directory.CreateDirectory(stage);
            using (var file = File.OpenRead(temp)) using (var zip = new ZipArchive(file,ZipArchiveMode.Read)) Extract(zip,stage,manifest);
            Files.WriteAtomic(Path.Combine(folder,KeptVersion.StagedName),signed);
            var record = new UpdateRecord { tag = manifest.Tag, from = Product.Version, install = store.Install,
                staged = stage, state = "staged", backup = Path.Combine(store.Install,".ocean-bay-backup-" + Product.Version) };
            record.removed = UpdateManifest.OpenStable(installed).files.Select(f => UpdateManifest.Local(f.path))
                .Except(manifest.files.Select(f => UpdateManifest.Local(f.path)),Files.Names).ToList();
            store.Publish(record);
        } finally { if (File.Exists(temp)) File.Delete(temp); }
    }
    internal static void Start(UpdateStore store,string tag) {
        Files.NoLinks(store.Helper);
        Directory.CreateDirectory(store.Helper);
        foreach (var name in new[]{"oceanbay-desktop.exe","oceanbay_pq.dll"}) {
            string target = Path.Combine(store.Helper,name);
            Files.NoLinks(target);
            File.Copy(Path.Combine(Product.Base,name),target,true);
        }
        var start = new ProcessStartInfo(Path.Combine(store.Helper,"oceanbay-desktop.exe"),
            "--apply-update \"" + store.Install + "\" " + Process.GetCurrentProcess().Id.ToString(CultureInfo.InvariantCulture) + " " + tag) {
            UseShellExecute = false, CreateNoWindow = true, WorkingDirectory = store.Helper };
        if (Product.ProfileDir != null) start.EnvironmentVariables["OCEANBAY_PROFILE_DIR"] = Product.ProfileDir;
        Process.Start(start).Dispose();
    }
}

internal sealed partial class Shell {
    bool checkingStable;
    async void CheckStable(bool manual) {
        if (checkingStable || demo || CliRun != null) return;
        checkingStable = true;
        try {
            var store = UpdateStore.Current;
            string signed = await Task.Run(() => StableFeed.Read("latest"));
            var m = UpdateManifest.OpenStable(signed);
            if (!IsVisible) return;
            if (m.version == Product.Version) KeptVersion.Remember(store,signed,Product.Version);
            if (!(Release.Number(m.Tag) > ReleaseNumber.Current)) {
                if (manual) Toast(T("updates"),T("upToDate"),"info");
                return;
            }
            if (!manual && StableFeed.Suppressed(store,m)) return;
            if (working || SavesHeld() || !layout.IsEnabled) {
                if (manual) Toast(T("updates"),T("rollbackBusy"),"info");
                return;
            }
            string notes = null;
            if (m.notes != null && !m.notes.TryGetValue(locale.Culture.Name,out notes) &&
                !m.notes.TryGetValue(locale.Culture.TwoLetterISOLanguageName,out notes)) m.notes.TryGetValue("en",out notes);
            Ask("OceanBay " + m.Tag + " · " + (m.package.size / 1048576.0).ToString("N1",locale.Culture) + " MiB",
                notes ?? "",T("installStable"),delegate {
                    if (working || SavesHeld()) return;
                    bool ready = false;
                    Work(() => Task.Run(delegate { StableFeed.Stage(store,signed); ready = true; }),T("updates"),null,delegate {
                        if (!ready || SavesHeld()) return;
                        StableFeed.Start(store,m.Tag);
                        ExitStatus = 0; Close();
                    });
                },false,null,T("deferStable"));
        } catch (Exception e) {
            if (!(Diagnostics.Unavailable(e) || e is Problem || e is ArgumentException ||
                  e is InvalidOperationException || e is System.ComponentModel.Win32Exception)) throw;
            if (manual) Toast(T("updates"),locale.Error(e),"error");
        } finally { checkingStable = false; }
    }
}
}
