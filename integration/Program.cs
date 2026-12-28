using System;
using System.Diagnostics;
using System.IO;
using System.Runtime.InteropServices;
using System.Threading;
using Highs;

class Program {
    [UnmanagedFunctionPointer(CallingConvention.Cdecl)]
    delegate void Callback(int type, IntPtr message, IntPtr output, IntPtr input, IntPtr data);
    [DllImport("highs")] static extern IntPtr Highs_create();
    [DllImport("highs")] static extern void Highs_destroy(IntPtr h);
    [DllImport("highs")] static extern IntPtr Highs_githash();
    [DllImport("highs")] static extern int Highs_setCallback(IntPtr h, Callback cb, IntPtr data);
    [DllImport("highs")] static extern int Highs_startCallback(IntPtr h, int type);
    [DllImport("highs")] static extern int Highs_readModel(IntPtr h, string file);
    [DllImport("highs")] static extern int Highs_setStringOptionValue(IntPtr h, string key, string value);
    [DllImport("highs")] static extern int Highs_setIntOptionValue(IntPtr h, string key, int value);
    [DllImport("highs")] static extern int Highs_run(IntPtr h);
    [DllImport("highs")] static extern int Highs_getModelStatus(IntPtr h);
    [DllImport("highs")] static extern double Highs_getObjectiveValue(IntPtr h);

    static void Check(bool passed) {
        if (!passed) throw new Exception("HiGHS callback contract failed");
    }

    static void Main(string[] args) {
        var name = args[1];
        bool timing = name == "cs.simplex-overhead";
        var path = Path.Combine(args[0], timing ? "transport.mps" : "small.mps");
        int threads = int.Parse(Environment.GetEnvironmentVariable("MT_INTEGRATION_THREADS"));
        int calls = 0;
        if (name == "cs.cancellation-token") {
            using var s = new HighsLpSolver();
            Check(s.setStringOptionValue("presolve", "off") == HighsStatus.kOk);
            Check(s.setStringOptionValue("solver", "simplex") == HighsStatus.kOk);
            Check(s.setIntOptionValue("threads", threads) == HighsStatus.kOk);
            Check(s.readModel(path) == HighsStatus.kOk);
            Check(s.run(new CancellationToken(true)) == HighsStatus.kWarning);
            Check(s.GetModelStatus() == HighsModelStatus.kInterrupt);
        } else {
            Check(timing || name == "cs.simplex-interrupt");
            Callback cb = (type, msg, output, input, data) => {
                if (type != 1) return;
                ++calls;
                if (!timing) Marshal.WriteInt32(input, 1);
            };
            double baseline = 0;
            for (int i = timing ? 0 : 1; i <= 1; i++) {
                IntPtr h = Highs_create();
                try {
                    Check(Highs_setStringOptionValue(h, "presolve", "off") == 0);
                    Check(Highs_setStringOptionValue(h, "solver", "simplex") == 0);
                    Check(Highs_setIntOptionValue(h, "threads", threads) == 0);
                    Check(Highs_readModel(h, path) == 0);
                    if (i == 1) {
                        Check(Highs_setCallback(h, cb, IntPtr.Zero) == 0);
                        Check(Highs_startCallback(h, 1) == 0);
                    }
                    var watch = Stopwatch.StartNew();
                    int status = Highs_run(h);
                    double seconds = watch.Elapsed.TotalSeconds;
                    Check(status >= 0 && (i == 0 || calls > 0));
                    if (timing) {
                        Check(Highs_getModelStatus(h) == 7 && Math.Abs(Highs_getObjectiveValue(h) - 12000) <= 1e-6);
                        Console.WriteLine($"seconds={seconds} calls={calls}");
                        if (i == 0) baseline = seconds;
                        else Check(seconds > 0 && seconds <= 1.5 * baseline);
                    } else Check(Highs_getModelStatus(h) == 17);
                } finally { Highs_destroy(h); GC.KeepAlive(cb); }
            }
        }
        Console.WriteLine($"PASS {name} calls={calls} revision={Marshal.PtrToStringAnsi(Highs_githash())}");
    }
}
