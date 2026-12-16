using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Threading;
using LibreHardwareMonitor.Hardware;

class Program
{
    private static volatile bool _running = true;

    static void WatchParentProcess(int parentPid)
    {
        var t = new Thread(() =>
        {
            try
            {
                using var proc = Process.GetProcessById(parentPid);
                proc.WaitForExit();
            }
            catch
            {
                // Parent already exited or inaccessible
            }
            _running = false;
            Environment.Exit(0);
        })
        {
            IsBackground = true
        };
        t.Start();
    }

    static void WatchStdinEof()
    {
        var t = new Thread(() =>
        {
            try
            {
                while (Console.In.Read() != -1) { }
            }
            catch
            {
            }
            _running = false;
            Environment.Exit(0);
        })
        {
            IsBackground = true
        };
        t.Start();
    }

    static bool IsDedicatedGpuName(string name)
    {
        string n = (name ?? "").ToLowerInvariant();
        string[] integratedKeys =
        {
            "uhd graphics",
            "iris",
            "hd graphics",
            "radeon(tm) graphics",
            "vega",
            "microsoft basic",
            "basic display"
        };
        foreach (string key in integratedKeys)
        {
            if (n.Contains(key))
                return false;
        }
        return true;
    }

    static List<(string Name, double Value)> CollectTempSensors(IHardware hw)
    {
        var list = new List<(string, double)>();
        try { hw.Update(); } catch { }

        try
        {
            foreach (var s in hw.Sensors)
            {
                if (s.SensorType == SensorType.Temperature && s.Value.HasValue)
                {
                    double val = s.Value.Value;
                    if (val > 10.0 && val < 125.0)
                        list.Add(((s.Name ?? "").ToLowerInvariant(), val));
                }
            }
        }
        catch { }

        try
        {
            foreach (var sub in hw.SubHardware)
            {
                try { sub.Update(); } catch { }
                foreach (var s in sub.Sensors)
                {
                    if (s.SensorType == SensorType.Temperature && s.Value.HasValue)
                    {
                        double val = s.Value.Value;
                        if (val > 10.0 && val < 125.0)
                            list.Add(((s.Name ?? "").ToLowerInvariant(), val));
                    }
                }
            }
        }
        catch { }

        return list;
    }

    static (int? CpuTemp, int? GpuTemp) ReadHardwareTemps(Computer computer)
    {
        int? cpuTemp = null;
        int? dedicatedGpu = null;
        int? fallbackGpu = null;

        foreach (var hw in computer.Hardware)
        {
            if (hw.HardwareType == HardwareType.Cpu)
            {
                double? coreMax = null;
                double? pkg = null;
                double? maxAny = null;

                foreach (var (name, val) in CollectTempSensors(hw))
                {
                    if (val >= 120.0) continue;
                    if (!maxAny.HasValue || val > maxAny.Value) maxAny = val;

                    if (name.Contains("core max"))
                        coreMax = val;
                    else if (name.Contains("package") || name.Contains("tctl") || name.Contains("tdie"))
                        pkg = val;
                }

                double? chosen = coreMax ?? pkg ?? maxAny;
                if (chosen.HasValue)
                {
                    int rounded = (int)Math.Round(chosen.Value);
                    if (rounded > 15 && rounded < 115)
                        cpuTemp = rounded;
                }
            }
            else if (
                hw.HardwareType == HardwareType.GpuNvidia ||
                hw.HardwareType == HardwareType.GpuAmd ||
                hw.HardwareType == HardwareType.GpuIntel)
            {
                double? primaryTemp = null;
                double? secondaryTemp = null;
                double? maxAny = null;

                foreach (var (name, val) in CollectTempSensors(hw))
                {
                    if (!maxAny.HasValue || val > maxAny.Value) maxAny = val;

                    if (name.Contains("gpu core") || name.Contains("core") || name.Contains("edge"))
                    {
                        if (!name.Contains("hot spot") && !name.Contains("hotspot"))
                            primaryTemp = val;
                    }
                    else if (name.Contains("gpu") || name.Contains("hot spot") || name.Contains("hotspot"))
                    {
                        secondaryTemp ??= val;
                    }
                }

                double? chosen = primaryTemp ?? secondaryTemp ?? maxAny;
                if (chosen.HasValue)
                {
                    int rounded = (int)Math.Round(chosen.Value);
                    if (rounded > 10 && rounded < 125)
                    {
                        bool isDedicated =
                            IsDedicatedGpuName(hw.Name) &&
                            (hw.HardwareType == HardwareType.GpuNvidia ||
                             hw.HardwareType == HardwareType.GpuAmd ||
                             hw.HardwareType == HardwareType.GpuIntel);

                        if (isDedicated)
                            dedicatedGpu ??= rounded;
                        else
                            fallbackGpu ??= rounded;
                    }
                }
            }
        }

        return (cpuTemp, dedicatedGpu ?? fallbackGpu);
    }

    static void Main(string[] args)
    {
        bool oneshot = false;
        for (int i = 0; i < args.Length; i++)
        {
            if (args[i] == "--once")
            {
                oneshot = true;
            }
            else if (args[i] == "--parent" && i + 1 < args.Length && int.TryParse(args[i + 1], out int pid))
            {
                WatchParentProcess(pid);
                i++;
            }
        }

        if (!oneshot)
        {
            WatchStdinEof();
        }

        Computer computer = null;
        bool reportedNoSensor = false;
        int cpuEmptyStreak = 0;

        try
        {
            computer = new Computer { IsCpuEnabled = true, IsGpuEnabled = true };
            computer.Open();

            while (_running)
            {
                var (cpuTemp, gpuTemp) = ReadHardwareTemps(computer);

                if (cpuTemp.HasValue)
                {
                    Console.WriteLine($"TEMP:{cpuTemp.Value}");
                    reportedNoSensor = false;
                    cpuEmptyStreak = 0;
                }
                else
                {
                    cpuEmptyStreak++;
                    if (!reportedNoSensor)
                    {
                        Console.WriteLine("ERR:NO_CPU_SENSOR");
                        reportedNoSensor = true;
                    }
                }

                if (gpuTemp.HasValue)
                {
                    Console.WriteLine($"GPU:{gpuTemp.Value}");
                }

                Console.Out.Flush();

                if (oneshot)
                    break;

                if (cpuEmptyStreak >= 6)
                {
                    cpuEmptyStreak = 0;
                    try { computer?.Close(); } catch { }
                    computer = new Computer { IsCpuEnabled = true, IsGpuEnabled = true };
                    computer.Open();
                }

                Thread.Sleep(1000);
            }
        }
        catch (Exception ex)
        {
            Console.WriteLine($"ERR:{ex.Message}");
            Console.Out.Flush();
        }
        finally
        {
            try { computer?.Close(); } catch { }
        }
    }
}
