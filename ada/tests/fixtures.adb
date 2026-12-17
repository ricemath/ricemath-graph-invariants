with Ada.Characters.Handling;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Ada.Text_IO;
with Ada.Unchecked_Conversion;
with Interfaces;

package body Fixtures is
   use type Ada.Containers.Count_Type;
   use type Ricemath_Graph_Invariants.Status_Kind;
   function Bits is new
     Ada.Unchecked_Conversion (Interfaces.Unsigned_64, Long_Float);

   function Split (Text : String; Sep : Character) return Strings.Vector is
      Result : Strings.Vector;
      Start  : Positive := Text'First;
   begin
      for I in Text'Range loop
         if Text (I) = Sep then
            Result.Append (Text (Start .. I - 1));
            Start := I + 1;
         end if;
      end loop;
      Result.Append (Text (Start .. Text'Last));
      return Result;
   end Split;

   function Read (Path : String) return Table is
      F       : Ada.Text_IO.File_Type;
      Result  : Table;
      Line_No : Natural := 0;
   begin
      Ada.Text_IO.Open (F, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (F) loop
         declare
            Text : constant String := Ada.Text_IO.Get_Line (F);
         begin
            Line_No := Line_No + 1;
            if Text'Length = 0 or else Text (Text'First) /= '#' then
               declare
                  Last : constant Natural :=
                    (if Text'Length > 0 and then Text (Text'Last) = ASCII.CR
                     then Text'Last - 1
                     else Text'Last);
                  R    : constant Strings.Vector :=
                    Split (Text (Text'First .. Last), ASCII.HT);
               begin
                  if Result.Columns.Is_Empty then
                     Result.Columns := R;
                  elsif R.Length /= Result.Columns.Length then
                     raise Fixture_Error
                       with
                         Path
                         & ": line"
                         & Natural'Image (Line_No)
                         & ": field count";
                  else
                     Result.Rows.Append (R);
                  end if;
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (F);
      if Result.Columns.Is_Empty then
         raise Fixture_Error with Path & ": no header";
      end if;
      return Result;
   exception
      when others =>
         if Ada.Text_IO.Is_Open (F) then
            Ada.Text_IO.Close (F);
         end if;
         raise;
   end Read;

   function Column (T : Table; Name : String) return Positive is
   begin
      for I in T.Columns.First_Index .. T.Columns.Last_Index loop
         if T.Columns.Element (I) = Name then
            return I;
         end if;
      end loop;
      raise Fixture_Error with "missing column " & Name;
   end Column;

   function Field (T : Table; R : Strings.Vector; Name : String) return String
   is (R.Element (Column (T, Name)));

   function Number (Text : String) return Long_Float is
      Lower : constant String := Ada.Characters.Handling.To_Lower (Text);
   begin
      if Lower = "nan" then
         return Bits (16#7FF8_0000_0000_0000#);
      elsif Lower = "inf"
        or else Lower = "+inf"
        or else Lower = "infinity"
        or else Lower = "+infinity"
      then
         return Bits (16#7FF0_0000_0000_0000#);
      elsif Lower = "-inf" or else Lower = "-infinity" then
         return Bits (16#FFF0_0000_0000_0000#);
      end if;
      return Long_Float'Value (Text);
   exception
      when Constraint_Error =>
         raise Fixture_Error with "bad number: " & Text;
   end Number;

   function Values (Text : String) return Numbers is
      Parts  : constant Strings.Vector := Split (Text, ';');
      Result :
        Numbers (1 .. (if Text = "-" then 0 else Natural (Parts.Length)));
   begin
      for I in Result'Range loop
         Result (I) := Number (Parts.Element (I));
      end loop;
      return Result;
   end Values;

   function Exact_Equal (Left, Right : String) return Boolean is
      L : constant Strings.Vector := Split (Left, ';');
      R : constant Strings.Vector := Split (Right, ';');
      use type Ricemath_Graph_Invariants.Coefficient;
   begin
      if Left = "-" or else Right = "-" then
         return Left = Right;
      elsif L.Length /= R.Length then
         return False;
      end if;
      for I in L.First_Index .. L.Last_Index loop
         if Ricemath_Graph_Invariants.Coefficient'Value (L.Element (I))
           /= Ricemath_Graph_Invariants.Coefficient'Value (R.Element (I))
         then
            return False;
         end if;
      end loop;
      return True;
   end Exact_Equal;

   function Difference (Left, Right : Numbers) return Long_Float is
      Result : Long_Float := 0.0;
   begin
      if Left'Length /= Right'Length then
         return Number ("inf");
      end if;
      for I in 0 .. Left'Length - 1 loop
         declare
            D : constant Long_Float :=
              abs (Left (Left'First + I) - Right (Right'First + I));
         begin
            if not (D <= Long_Float'Last) then
               return Number ("inf");
            end if;
            Result := Long_Float'Max (Result, D);
         end;
      end loop;
      return Result;
   end Difference;

   function Error_Ok
     (Want : String; Got : Ricemath_Graph_Invariants.Error) return Boolean;

   function Error_Ok
     (Want : String; Got : Ricemath_Graph_Invariants.Error) return Boolean is
   begin
      if Want = "NoValue" then
         return Got.Kind = Ricemath_Graph_Invariants.No_Value;
      elsif Ada.Strings.Fixed.Index (Want, "InvalidInput:") = Want'First then
         return
           Got.Kind = Ricemath_Graph_Invariants.Invalid_Input
           and then Ricemath_Graph_Invariants.Image (Got.Name)
                    = Want (Want'First + 13 .. Want'Last);
      end if;
      return False;
   end Error_Ok;

   function Replay
     (T        : Table;
      Name     : String;
      Evaluate : not null access function (R : Strings.Vector) return Outcome;
      Epsilon  : Long_Float := 0.0) return Report
   is
      Result : Report;
      procedure Check (R : Strings.Vector);
      procedure Check (R : Strings.Vector) is
         Got        : constant Outcome := Evaluate (R);
         Want_Error : constant String := Field (T, R, "error");
         O          : constant String := Field (T, R, "o");
         X          : constant String := Field (T, R, "x");
         Y          : constant String := To_String (Got.Value);
         Passed     : Boolean;
      begin
         Result.Rows := Result.Rows + 1;
         if Want_Error /= "-" then
            Result.Error_Rows := Result.Error_Rows + 1;
            Passed := Error_Ok (Want_Error, Got.Fault);
         elsif Got.Fault.Kind /= Ricemath_Graph_Invariants.Ok then
            Passed := False;
         else
            if X /= "-" then
               Result.X_Rows := Result.X_Rows + 1;
            end if;
            if Epsilon = 0.0 then
               Passed :=
                 Exact_Equal (Y, O)
                 and then (X = "-" or else Exact_Equal (Y, X));
            else
               declare
                  Unit  : constant Long_Float :=
                    Epsilon * Number (Field (T, R, "scale"));
                  Bound : constant Long_Float :=
                    Number (Field (T, R, "k")) * Unit;
                  Err   : constant Long_Float :=
                    Difference (Values (Y), Values (O));
               begin
                  Result.Worst := Long_Float'Max (Result.Worst, Err / Unit);
                  Passed :=
                    Err <= Bound
                    and then (X = "-"
                              or else Difference (Values (Y), Values (X))
                                      <= Bound
                                         + Difference
                                             (Values (X), Values (O)));
               end;
            end if;
         end if;
         if not Passed then
            Result.Failed_Rows := Result.Failed_Rows + 1;
         end if;
      end Check;
   begin
      for R of T.Rows loop
         if Field (T, R, "function") = Name then
            Check (R);
         end if;
      end loop;
      if Result.Rows = 0 then
         raise Fixture_Error with "no rows: " & Name;
      end if;
      return Result;
   end Replay;
end Fixtures;
