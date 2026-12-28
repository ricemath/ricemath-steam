Imports RiceMath.Steam

Module Example
    Sub Main()
        Dim s As State = Steam.Region1(3.0, 300.0)
        Console.WriteLine("rho = " & s.Rho.ToString("F6", Globalization.CultureInfo.InvariantCulture) & " kg/m3")
        Try
            Steam.Region1(-1.0, 300.0)
        Catch e As SteamException
            Console.WriteLine(e.Kind.ToString() & " " & e.Field & ": " & e.Reason)
        End Try
    End Sub
End Module
