Imports System.Globalization
Imports System.IO
Imports System.Reflection
Imports System.Text.RegularExpressions
Imports RiceMath.Steam

' A plain test program: it prints each failure and returns 1 when a test fails.
Module VbTests
    Private ReadOnly Failures As New List(Of String)
    Private ReadOnly Inv As CultureInfo = CultureInfo.InvariantCulture

    Private Sub Require(ok As Boolean, message As String)
        If Not ok Then Failures.Add(message)
    End Sub

    Private Function Root() As String
        Dim dir As DirectoryInfo = New DirectoryInfo(AppContext.BaseDirectory)
        While dir IsNot Nothing AndAlso Not File.Exists(Path.Combine(dir.FullName, "capi/include/ricemath_steam.h"))
            dir = dir.Parent
        End While
        If dir Is Nothing Then Throw New InvalidOperationException("repository root not found")
        Return dir.FullName
    End Function

    Private Function Num(s As String) As Double
        Select Case s
            Case "nan" : Return Double.NaN
            Case "inf" : Return Double.PositiveInfinity
            Case "-inf" : Return Double.NegativeInfinity
            Case Else : Return Double.Parse(s, Inv)
        End Select
    End Function

    ' Rows of a tab separated file that start with one of the wanted function names.
    Private Function Rows(path As String, ParamArray names() As String) As List(Of String())
        Dim list As New List(Of String())
        For Each line As String In File.ReadLines(path)
            If line.StartsWith("#", StringComparison.Ordinal) OrElse line.Length = 0 Then Continue For
            Dim r() As String = line.Split(ControlChars.Tab)
            If names.Contains(r(0)) Then list.Add(r)
        Next
        Return list
    End Function

    Private Function Bound(r() As String, eps As Double) As Double
        Return Num(r(6)) * eps * Num(r(5))
    End Function

    ' Form: numbers only (Double), compared with the replay rows at the bound of each row.
    Private Sub NumbersOnly(fixtures As String)
        Dim n As Integer = 0
        For Each r As String() In Rows(Path.Combine(fixtures, "values.tsv"), "saturation_pressure")
            If r(3) <> "-" Then Continue For
            Dim y As Double = Steam.SaturationPressure(Num(r(1)))
            Require(Math.Abs(y - Num(r(4))) <= Bound(r, Math.Pow(2, -52)), "saturation_pressure " & r(1))
            n += 1
        Next
        Require(n > 5, "numbers only: too few rows " & n)
    End Sub

    ' Form: Single (float).
    Private Sub SingleForm(fixtures As String)
        Dim n As Integer = 0
        For Each r As String() In Rows(Path.Combine(fixtures, "values_f32.tsv"), "saturation_pressure")
            If r(3) <> "-" Then Continue For
            Dim y As Single = Steam.SaturationPressure(CSng(Num(r(1))))
            Require(Math.Abs(CDbl(y) - Num(r(4))) <= Bound(r, Math.Pow(2, -23)), "saturation_pressure f32 " & r(1))
            n += 1
        Next
        Require(n > 5, "single: too few rows " & n)
    End Sub

    ' Form: structure (State record struct).
    Private Sub StructForm(fixtures As String)
        Dim n As Integer = 0
        For Each r As String() In Rows(Path.Combine(fixtures, "values.tsv"), "region1.rho", "region1.h")
            If r(3) <> "-" Then Continue For
            Dim s As State = Steam.Region1(Num(r(1)), Num(r(2)))
            Dim y As Double = If(r(0) = "region1.rho", s.Rho, s.H)
            Require(Math.Abs(y - Num(r(4))) <= Bound(r, Math.Pow(2, -52)), r(0) & " " & r(1) & " " & r(2))
            n += 1
        Next
        Require(n > 5, "struct: too few rows " & n)
    End Sub

    Private Function Near(g As Double, w As Double, scale As Double) As Boolean
        Return Math.Abs(g - w) <= 0.000000001 * Math.Max(Math.Abs(g), Math.Abs(w)) + 0.00000000000001 * (1.0 + Math.Abs(scale))
    End Function

    ' Form: array (Double()), compared with the reference table of the uncertain calls (std_dev 0).
    Private Sub ArrayForm(data As String)
        Dim n As Integer = 0
        For Each c As String() In Rows(Path.Combine(data, "uncertain_reference.tsv"), "thermal_coefficients_pt")
            Dim x() As Double = c(1).Split(","c).Select(AddressOf Num).ToArray()
            Dim k As Integer = Integer.Parse(c(2), Inv)
            Dim got() As Double = Steam.ThermalCoefficientsPt(x(0), x(1))
            Require(got.Length = 3, "array length")
            Require(Near(got(k), Num(c(3)), 0.0), "thermal_coefficients_pt " & c(1) & " " & k)
            n += 1
        Next
        Require(n > 2, "array: too few rows " & n)
    End Sub

    ' Form: measured number with a standard deviation.
    Private Sub MeasuredForm(data As String)
        Dim n As Integer = 0
        For Each c As String() In Rows(Path.Combine(data, "uncertain_reference.tsv"), "region1")
            Dim x() As Double = c(1).Split(","c).Select(AddressOf Num).ToArray()
            Dim k As Integer = Integer.Parse(c(2), Inv)
            Dim s As StateMeasured = Steam.Region1(Measured.Exact(x(0)), Measured.Exact(x(1)))
            Dim r As MeasuredResult = s.ToArray()(k)
            Require(Near(r.Value, Num(c(3)), 0.0), "region1 measured value " & c(1))
            Require(r.StdDev = 0.0, "exact input gives std_dev 0")
            Require(Near(r.Gradient(0), Num(c(4)), r.Value) AndAlso Near(r.Gradient(1), Num(c(5)), r.Value), "region1 gradient " & c(1))
            n += 1
        Next
        Require(n > 5, "measured: too few rows " & n)
        Dim m As StateMeasured = Steam.Region1(New Measured(3.0, 0.05), New Measured(300.0, 2.0))
        Require(m.H.StdDev > 0.0, "measured: std_dev is not positive")
        Require(Steam.SaturationPressure(New Measured(273.4, 0.2)).Warnings.Count > 0, "measured: no near_limit warning")
    End Sub

    ' Form: a rejected input throws SteamException with its kind and field.
    Private Sub Rejected()
        Dim caught As SteamException = Nothing
        Try
            Steam.Region1(-1.0, 300.0)
        Catch e As SteamException
            caught = e
        End Try
        Require(caught IsNot Nothing, "no exception for Region1(-1, 300)")
        If caught IsNot Nothing Then
            Require(caught.Kind = ErrorKind.InvalidInput, "kind " & caught.Kind.ToString())
            Require(caught.Field = "p", "field " & caught.Field)
            Require(caught.Reason.Length > 0, "reason is empty")
        End If
    End Sub

    ' Each function name on the page exists in the assembly.
    Private Sub PageNames(repo As String)
        Dim page As String = File.ReadAllText(Path.Combine(repo, "vb/README.md"))
        Dim have As New HashSet(Of String)(GetType(Steam).GetMethods(BindingFlags.Public Or BindingFlags.Static).Select(Function(m) m.Name))
        Dim count As Integer = 0
        For Each m As Match In Regex.Matches(page, "^### `(\w+)`", RegexOptions.Multiline)
            Require(have.Contains(m.Groups(1).Value), "page names " & m.Groups(1).Value & ", the assembly has no such function")
            count += 1
        Next
        Require(count > 30, "page has too few function sections: " & count)
    End Sub

    Function Main() As Integer
        Dim repo As String = Root()
        Dim fixtures As String = Path.Combine(repo, "tests/fixtures")
        Dim data As String = Path.Combine(repo, "tests/data")
        NumbersOnly(fixtures)
        SingleForm(fixtures)
        StructForm(fixtures)
        ArrayForm(data)
        MeasuredForm(data)
        Rejected()
        PageNames(repo)
        For Each f As String In Failures.Take(30)
            Console.Error.WriteLine("FAIL: " & f)
        Next
        Console.WriteLine(If(Failures.Count = 0, "vb tests ok", "vb tests: " & Failures.Count & " failures"))
        Return If(Failures.Count = 0, 0, 1)
    End Function
End Module
