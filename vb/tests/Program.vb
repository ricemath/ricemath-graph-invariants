Imports RiceMath.GraphInvariants
Module M
    Sub Main()
        Dim g As Graph = GraphInvariants.GraphPath(5)
        Dim buf(9) As Double
        Dim c As Integer = GraphInvariants.AdjacencySpectrum(g, buf)
        Dim e As Graph = GraphInvariants.GraphFromEdges(3, New Integer() {0, 1})
        Console.WriteLine(c)
    End Sub
End Module
