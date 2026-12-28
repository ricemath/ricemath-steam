Imports RiceMath.Steam

Module Example
    Sub Main()
        Dim s As State = Steam.Region1(3.0, 300.0)
        Console.WriteLine("rho = " & s.Rho.ToString("F6", Globalization.CultureInfo.InvariantCulture) & " kg/m3")
    End Sub
End Module
