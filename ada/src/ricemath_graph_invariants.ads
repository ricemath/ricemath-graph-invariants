with Interfaces;

--  Graph invariants of small graphs. An error is a value, not an exception.
--  This unit has no float arithmetic, so SPARK_Mode is On.
package Ricemath_Graph_Invariants
  with SPARK_Mode => On, Pure
is

   Version : constant String := "0.1.1";

   --  The public limits of src/.
   Max_Vertices : constant := 32;
   Max_Domination_Vertices : constant := 24;
   Max_Tutte_Edges : constant := 24;

   --  Text of an error name or reason, held in a fixed buffer.
   Max_Text : constant := 160;

   type Text is record
      Length : Natural range 0 .. Max_Text := 0;
      Data   : String (1 .. Max_Text) := (others => ' ');
   end record;

   function Make (S : String) return Text
   with Pre => S'Length <= Max_Text;

   function Image (T : Text) return String
   with Post => Image'Result'Length = T.Length;

   --  The kinds of the Rust Error enum, with Ok for a value.
   type Status_Kind is (Ok, Invalid_Input, No_Value);

   type Error (Kind : Status_Kind := Ok) is record
      case Kind is
         when Ok =>
            null;
         when Invalid_Input =>
            Name   : Text;
            Reason : Text;
         when No_Value =>
            No_Value_Reason : Text;
      end case;
   end record;

   function Invalid (Name, Reason : String) return Error
   with
     Pre =>
       Name'Length <= Max_Text
       and then Reason'Length <= Max_Text,
     Post => Invalid'Result.Kind = Invalid_Input;

   function No_Value_Error (Reason : String) return Error
   with Pre => Reason'Length <= Max_Text,
        Post => No_Value_Error'Result.Kind = No_Value;

   function Overflow return Error
   with Post => Overflow'Result.Kind = No_Value;

   --  The Rust Display text of an error ("ok" for Ok).
   function Display (E : Error) return String;

   --  A bitset graph: row I holds the neighbours of vertex I.
   type Row is mod 2 ** 32;
   type Row_Array is array (0 .. Max_Vertices - 1) of Row;

   type Graph is record
      Vertex_Count : Natural range 0 .. Max_Vertices := 0;
      Rows         : Row_Array := (others => 0);
   end record;

   --  Integer polynomials, with 128-bit coefficients as in Rust.
   type Coefficient is range -(2 ** 127) .. 2 ** 127 - 1;
   type Coefficient_Array is array (0 .. Max_Vertices) of Coefficient;

   type Int_Poly is record
      Coeffs : Coefficient_Array := (others => 0);
      Len    : Positive range 1 .. Max_Vertices + 1 := 1;
   end record;

   type Tutte_Array is
     array (0 .. Max_Tutte_Edges, 0 .. Max_Tutte_Edges) of Coefficient;

   type Tutte_Poly is record
      Coeffs : Tutte_Array := (others => (others => 0));
   end record;

end Ricemath_Graph_Invariants;
