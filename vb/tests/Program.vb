Imports System.Globalization
Imports System.IO
Imports System.Reflection
Imports System.Text.RegularExpressions
Imports RiceMath.GraphInvariants

' Console tests for the Visual Basic calls. The exit code is not zero when a test fails.
' Replay data: the files under tests/fixtures, as the C# tests use them.
Module Program
    Private failures As Integer
    Private checks As Integer

    Private Sub Check(ok As Boolean, what As String)
        checks += 1
        If Not ok Then
            failures += 1
            Console.Error.WriteLine("FAIL: " & what)
        End If
    End Sub

    Private Function Root() As String
        Dim dir As String = AppContext.BaseDirectory
        While dir IsNot Nothing AndAlso Not File.Exists(Path.Combine(dir, "capi", "include", "ricemath_graphinv.h"))
            dir = Path.GetDirectoryName(dir)
        End While
        If dir Is Nothing Then Throw New InvalidOperationException("repository root not found")
        Return dir
    End Function

    Private Function Rows(file As String) As List(Of String())
        Dim result As New List(Of String())
        Dim first As Boolean = True
        For Each line As String In System.IO.File.ReadLines(file)
            If line.Length = 0 OrElse line(0) = "#"c Then Continue For
            If first Then
                first = False
                Continue For
            End If
            result.Add(line.Split(vbTab(0)))
        Next
        Return result
    End Function

    Private Function ParseInt(s As String) As Integer
        Return Integer.Parse(s, CultureInfo.InvariantCulture)
    End Function

    Private Function ParseDouble(s As String) As Double
        Return Double.Parse(s, CultureInfo.InvariantCulture)
    End Function

    Private Function ParseGraph(text As String) As Graph
        Dim parts() As String = text.Split(":"c)
        Dim n As Integer = ParseInt(parts(0))
        Dim edges As New List(Of Integer)
        If parts(1).Length > 0 Then
            For Each e As String In parts(1).Split(","c)
                Dim uv() As String = e.Split("-"c)
                edges.Add(ParseInt(uv(0)))
                edges.Add(ParseInt(uv(1)))
            Next
        End If
        Return GraphInvariants.GraphFromEdges(n, edges.ToArray())
    End Function

    Private Function Pascal(s As String) As String
        Dim sb As New System.Text.StringBuilder()
        For Each p As String In s.Split("_"c)
            sb.Append(Char.ToUpperInvariant(p(0))).Append(p.Substring(1))
        Next
        Return sb.ToString()
    End Function

    Private Function Join(items As IEnumerable(Of String)) As String
        Return String.Join(";", items)
    End Function

    Private Function Format(value As Object) As String
        If TypeOf value Is Poly Then
            Dim p As Poly = DirectCast(value, Poly)
            Return Join(p.Coefficients.Select(Function(c) Convert.ToString(c, CultureInfo.InvariantCulture)))
        End If
        If TypeOf value Is Tutte Then
            Dim t As Tutte = DirectCast(value, Tutte)
            Dim parts As New List(Of String) From {t.XDegree.ToString(CultureInfo.InvariantCulture), t.YDegree.ToString(CultureInfo.InvariantCulture)}
            For i As Integer = 0 To CInt(t.XDegree)
                For j As Integer = 0 To CInt(t.YDegree)
                    parts.Add(Convert.ToString(t.Coefficient(i, j), CultureInfo.InvariantCulture))
                Next
            Next
            Return Join(parts)
        End If
        If TypeOf value Is IFormattable Then
            Return DirectCast(value, IFormattable).ToString(Nothing, CultureInfo.InvariantCulture)
        End If
        If value Is Nothing Then Return String.Empty
        Return value.ToString()
    End Function

    ' Numbers only, structures (Poly, Tutte) and rejected inputs: replay of exact.tsv.
    Private Sub ReplayExact(rootDir As String)
        For Each r As String() In Rows(Path.Combine(rootDir, "tests", "fixtures", "exact.tsv"))
            Dim m As MethodInfo = GetType(GraphInvariants).GetMethod(Pascal(r(0)))
            If m Is Nothing Then
                Check(False, "no method for " & r(0))
                Continue For
            End If
            Dim args As New List(Of Object)
            If r(2) <> "-" Then args.Add(ParseGraph(r(2)))
            If r(3) <> "-" Then
                For Each x As String In r(3).Split(";"c)
                    args.Add(ParseInt(x))
                Next
            End If
            Dim label As String = r(0) & " " & r(1)
            Try
                Dim got As String = Format(m.Invoke(Nothing, args.ToArray()))
                Check(r(4) = "-" AndAlso got = r(5), label & ": got " & got & " want " & r(5))
            Catch e As TargetInvocationException When TypeOf e.InnerException Is RiceMathException
                Dim x As RiceMathException = DirectCast(e.InnerException, RiceMathException)
                Check(r(4) <> "-" AndAlso r(4).StartsWith(x.Kind.ToString(), StringComparison.Ordinal), label & ": error " & x.Kind.ToString() & " want " & r(4))
            End Try
        Next
    End Sub

    Private Function ParseList(s As String) As Double()
        If s = "-" Then Return Array.Empty(Of Double)()
        Return s.Split(";"c).Select(Function(x) ParseDouble(x)).ToArray()
    End Function

    Private Function SpectrumDouble(name As String, g As Graph, buf As Double()) As Integer
        Select Case name
            Case "adjacency_spectrum" : Return GraphInvariants.AdjacencySpectrum(g, buf)
            Case "laplacian_spectrum" : Return GraphInvariants.LaplacianSpectrum(g, buf)
            Case "signless_laplacian_spectrum" : Return GraphInvariants.SignlessLaplacianSpectrum(g, buf)
            Case Else : Return GraphInvariants.NormalizedLaplacianSpectrum(g, buf)
        End Select
    End Function

    Private Function SpectrumSingle(name As String, g As Graph, buf As Single()) As Integer
        Select Case name
            Case "adjacency_spectrum" : Return GraphInvariants.AdjacencySpectrum(g, buf)
            Case "laplacian_spectrum" : Return GraphInvariants.LaplacianSpectrum(g, buf)
            Case "signless_laplacian_spectrum" : Return GraphInvariants.SignlessLaplacianSpectrum(g, buf)
            Case Else : Return GraphInvariants.NormalizedLaplacianSpectrum(g, buf)
        End Select
    End Function

    ' Arrays: the double spectra (values.tsv). Single: the float spectra (values_f32.tsv).
    Private Sub ReplaySpectra(rootDir As String, file As String, isSingle As Boolean)
        Dim eps As Double = If(isSingle, Math.Pow(2, -23), Math.Pow(2, -52))
        For Each r As String() In Rows(Path.Combine(rootDir, "tests", "fixtures", file))
            Dim g As Graph = ParseGraph(r(2))
            Dim length As Integer = ParseInt(r(3))
            If r(4) <> "-" Then
                Dim failed As RiceMathException = Nothing
                Try
                    SpectrumDouble(r(0), g, New Double(length - 1) {})
                Catch e As RiceMathException
                    failed = e
                End Try
                Check(failed IsNot Nothing AndAlso r(4).StartsWith(failed.Kind.ToString(), StringComparison.Ordinal), file & " " & r(0) & " " & r(1) & ": error")
                Continue For
            End If
            Dim want() As Double = ParseList(r(5))
            Dim scale As Double = ParseDouble(r(6))
            Dim k As Double = ParseDouble(r(7))
            Dim got() As Double
            If isSingle Then
                Dim buf As Single() = New Single(length - 1) {}
                Dim c As Integer = SpectrumSingle(r(0), g, buf)
                got = buf.Take(c).Select(Function(x) CDbl(x)).ToArray()
            Else
                Dim buf As Double() = New Double(length - 1) {}
                Dim c As Integer = SpectrumDouble(r(0), g, buf)
                got = buf.Take(c).ToArray()
            End If
            Dim ok As Boolean = got.Length = want.Length
            Dim i As Integer = 0
            While ok AndAlso i < got.Length
                ok = Math.Abs(got(i) - want(i)) <= k * eps * scale
                i += 1
            End While
            Check(ok, file & " " & r(0) & " " & r(1))
        Next
    End Sub

    ' A rejected input: the exception has the kind and the field.
    Private Sub Errors()
        Dim caught As RiceMathException = Nothing
        Try
            GraphInvariants.GraphEmpty(33)
        Catch e As RiceMathException
            caught = e
        End Try
        Check(caught IsNot Nothing, "graph_empty(33) throws RiceMathException")
        If caught IsNot Nothing Then
            Check(caught.Kind = ErrorKind.InvalidInput, "graph_empty(33) kind " & caught.Kind.ToString())
            Check(caught.Field IsNot Nothing, "graph_empty(33) has a field")
            Check(caught.Field.Length > 0 OrElse caught.Reason.Length > 0 OrElse caught.ArgumentPosition.HasValue, "error has fields")
            Console.WriteLine("error example: kind " & caught.Kind.ToString() & ", field '" & caught.Field & "'")
        End If
        Dim noValue As RiceMathException = Nothing
        Try
            GraphInvariants.Diameter(GraphInvariants.GraphEmpty(0))
        Catch e As RiceMathException
            noValue = e
        End Try
        Check(noValue IsNot Nothing AndAlso noValue.Kind = ErrorKind.NoValue, "diameter of the empty graph is NoValue")
        Dim tooShort As RiceMathException = Nothing
        Try
            GraphInvariants.AdjacencySpectrum(GraphInvariants.GraphPath(5), New Double(1) {})
        Catch e As RiceMathException
            tooShort = e
        End Try
        Check(tooShort IsNot Nothing, "spectrum with an output that is too tooShort is rejected")
        Check(GraphInvariants.MaximumMatching(GraphInvariants.GraphPath(4)).Length = 2, "maximum matching of P4")
        Check(GraphInvariants.IsBipartite(GraphInvariants.GraphCycle(4)), "C4 is bipartite")
    End Sub

    ' Each function name on the page exists in the assembly.
    Private Sub Page(rootDir As String)
        Dim text As String = File.ReadAllText(Path.Combine(rootDir, "vb", "README.md"))
        Dim section As String = text.Substring(text.IndexOf(vbLf & "## Functions", StringComparison.Ordinal))
        Dim endAt As Integer = section.IndexOf(vbLf & "## Release notes", StringComparison.Ordinal)
        If endAt > 0 Then section = section.Substring(0, endAt)
        Dim names As List(Of String) = Regex.Matches(section, "^### (\w+)\s*$", RegexOptions.Multiline).Select(Function(m) m.Groups(1).Value).ToList()
        Check(names.Count > 100, "function names on the page: " & names.Count.ToString(CultureInfo.InvariantCulture))
        For Each n As String In names
            Check(GetType(GraphInvariants).GetMethods().Any(Function(x) x.Name = n), "page names a function that the assembly does not have: " & n)
        Next
    End Sub

    Function Main() As Integer
        Dim rootDir As String = Root()
        ReplayExact(rootDir)
        ReplaySpectra(rootDir, "values.tsv", False)
        ReplaySpectra(rootDir, "values_f32.tsv", True)
        Errors()
        Page(rootDir)
        Console.WriteLine(checks.ToString(CultureInfo.InvariantCulture) & " checks, " & failures.ToString(CultureInfo.InvariantCulture) & " failures")
        Return If(failures = 0, 0, 1)
    End Function
End Module
