using System;
using System.Runtime.InteropServices;
using Highs;

class Consumer {
    [DllImport("highs")] static extern IntPtr Highs_githash();

    static void Main(string[] args) {
        using var solver = new HighsLpSolver();
        bool extras = args[1] == "with";
        var selected = solver.setStringOptionValue("solver", "hipo");
        if (selected != (extras ? HighsStatus.kOk : HighsStatus.kError))
            throw new Exception("unexpected HiPO availability");
        if (!extras && solver.setStringOptionValue("solver", "ipx") != HighsStatus.kOk)
            throw new Exception("cannot select IPX");
        if (solver.setIntOptionValue("threads", int.Parse(args[2])) != HighsStatus.kOk ||
            solver.setStringOptionValue("presolve", "off") != HighsStatus.kOk ||
            solver.readModel(args[0]) != HighsStatus.kOk || solver.run() != HighsStatus.kOk ||
            solver.GetModelStatus() != HighsModelStatus.kOptimal ||
            !(Math.Abs(solver.getObjectiveValue() - 65) <= 1e-6)) throw new Exception("LP solve failed");
        Console.WriteLine($"optimum=65 revision={Marshal.PtrToStringAnsi(Highs_githash())}");
    }
}
