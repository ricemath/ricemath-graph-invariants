with Ada.Containers.Indefinite_Vectors;
with Ada.Strings.Unbounded;
with Ricemath_Graph_Invariants;

--  Test support uses allocation and float arithmetic, outside SPARK.

package Fixtures
  with SPARK_Mode => Off
is
   package Strings is new Ada.Containers.Indefinite_Vectors (Positive, String);
   use type Strings.Vector;
   package Row_Vectors is new
     Ada.Containers.Indefinite_Vectors (Positive, Strings.Vector);
   type Table is record
      Columns : Strings.Vector;
      Rows    : Row_Vectors.Vector;
   end record;
   Fixture_Error : exception;
   function Split (Text : String; Sep : Character) return Strings.Vector;
   function Read (Path : String) return Table;
   function Column (T : Table; Name : String) return Positive;
   function Field (T : Table; R : Strings.Vector; Name : String) return String;
   function Number (Text : String) return Long_Float;
   type Numbers is array (Positive range <>) of Long_Float;
   function Values (Text : String) return Numbers;
   function Exact_Equal (Left, Right : String) return Boolean;
   function Difference (Left, Right : Numbers) return Long_Float;
   type Outcome is record
      Value : Ada.Strings.Unbounded.Unbounded_String;
      Fault : Ricemath_Graph_Invariants.Error;
   end record;
   type Report is record
      Rows, Error_Rows, X_Rows, Failed_Rows : Natural := 0;
      Worst                                 : Long_Float := 0.0;
   end record;
   --  Epsilon = 0 selects integer equality. Otherwise use each row's bound.
   function Replay
     (T        : Table;
      Name     : String;
      Evaluate : not null access function (R : Strings.Vector) return Outcome;
      Epsilon  : Long_Float := 0.0) return Report;
end Fixtures;
