Imports RiceMath.GraphInvariants

Module Example
    Sub Main()
        Dim petersen As Graph = GraphInvariants.GraphPetersen()
        Console.WriteLine("SpanningTreeCount: " & GraphInvariants.SpanningTreeCount(petersen).ToString())
        Console.WriteLine("ChromaticNumber: " & GraphInvariants.ChromaticNumber(petersen).ToString())
        Console.WriteLine("Girth: " & GraphInvariants.Girth(petersen).ToString())
        Try
            GraphInvariants.Diameter(GraphInvariants.GraphEmpty(0))
        Catch ex As RiceMathException
            Console.WriteLine("Diameter(empty): " & ex.Kind.ToString() & " | " & ex.Field & " | " & ex.Reason)
        End Try
    End Sub
End Module
