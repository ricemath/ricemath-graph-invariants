with Ricemath_Graph_Invariants.Charpoly;

package body Ricemath_Graph_Invariants.Families
  with SPARK_Mode => On
is
   use Exact;
   use type Charpoly.Count;
   function Limit_Error return Error;
   function Limit_Error return Error
   is (Invalid ("n", "n is above the largest value of this function"));
   function Labeled_Graph_Count (N : Natural) return Result is
   begin
      if N > 16 then
         return (0, Limit_Error);
      end if;
      return Power (2, N * (if N = 0 then 0 else N - 1) / 2);
   end Labeled_Graph_Count;
   function Connected_Labeled_Graph_Count (N : Natural) return Result is
      C   : array (0 .. 16) of Result := [others => Value (0)];
      Sum : Result;
   begin
      if N > 16 then
         return (0, Limit_Error);
      elsif N = 0 then
         return Value (1);
      end if;
      for M in 1 .. N loop
         Sum := Value (0);
         for K in 1 .. M - 1 loop
            Sum :=
              Add
                (Sum,
                 Multiply
                   (Multiply (Choose (M - 1, K - 1), C (K)),
                    Labeled_Graph_Count (M - K)));
         end loop;
         C (M) := Subtract (Labeled_Graph_Count (M), Sum);
         if C (M).Fault.Kind /= Ok then
            return C (M);
         end if;
      end loop;
      return C (N);
   end Connected_Labeled_Graph_Count;
   function Labeled_Tree_Count (N : Natural) return Result is
   begin
      if N > 28 then
         return (0, Limit_Error);
      elsif N < 2 then
         return Value (1);
      end if;
      return Power (Count (N), N - 2);
   end Labeled_Tree_Count;
   function Labeled_Rooted_Tree_Count (N : Natural) return Result is
   begin
      if N > 27 then
         return (0, Limit_Error);
      elsif N = 0 then
         return Value (0);
      end if;
      return Power (Count (N), N - 1);
   end Labeled_Rooted_Tree_Count;
   function Labeled_Forest_Count (N : Natural) return Result is
      F   : array (0 .. 28) of Result := [others => Value (0)];
      Sum : Result;
   begin
      if N > 28 then
         return (0, Limit_Error);
      end if;
      F (0) := Value (1);
      for M in 1 .. N loop
         Sum := Value (0);
         for K in 1 .. M loop
            Sum :=
              Add
                (Sum,
                 Multiply
                   (Multiply (Choose (M - 1, K - 1), Labeled_Tree_Count (K)),
                    F (M - K)));
         end loop;
         F (M) := Sum;
         if Sum.Fault.Kind /= Ok then
            return Sum;
         end if;
      end loop;
      return F (N);
   end Labeled_Forest_Count;
   function Labeled_Even_Graph_Count (N : Natural) return Result is
   begin
      if N > 17 then
         return (0, Limit_Error);
      end if;
      return Power (2, (if N < 2 then 0 else (N - 1) * (N - 2) / 2));
   end Labeled_Even_Graph_Count;
   function Labeled_Bicoloured_Graph_Count (N : Natural) return Result is
      Sum : Result := Value (0);
   begin
      if N > 20 then
         return (0, Limit_Error);
      end if;
      for K in 0 .. N loop
         Sum := Add (Sum, Multiply (Choose (N, K), Power (2, K * (N - K))));
      end loop;
      return Sum;
   end Labeled_Bicoloured_Graph_Count;
   type Table is array (0 .. 84) of Result;
   function Rooted_Counts (N : Natural) return Table;
   function Rooted_Counts (N : Natural) return Table is
      R       : Table := [others => Value (0)];
      S       : Table := [others => Value (0)];
      Sk, Sum : Result;
   begin
      R (1) := Value (1);
      for M in 1 .. N - 1 loop
         Sk := Value (0);
         for D in 1 .. M loop
            if M mod D = 0 then
               Sk := Add (Sk, Multiply (Value (Count (D)), R (D)));
            end if;
         end loop;
         S (M) := Sk;
         Sum := Value (0);
         for K in 1 .. M loop
            Sum := Add (Sum, Multiply (S (K), R (M - K + 1)));
         end loop;
         if Sum.Fault.Kind /= Ok then
            R (M + 1) := Sum;
            return R;
         end if;
         --  The division is exact in theory; a remainder is an overflow.
         if Sum.Value mod Count (M) /= 0 then
            R (M + 1) := (0, Overflow);
            return R;
         end if;
         R (M + 1) := Value (Sum.Value / Count (M));
      end loop;
      return R;
   end Rooted_Counts;
   function Unlabeled_Rooted_Tree_Count (N : Natural) return Result is
   begin
      if N > 84 then
         return (0, Limit_Error);
      elsif N = 0 then
         return Value (0);
      end if;
      return Rooted_Counts (N) (N);
   end Unlabeled_Rooted_Tree_Count;
   function Unlabeled_Tree_Count (N : Natural) return Result is
      R     : Table;
      Pairs : Result := Value (0);
   begin
      if N > 84 then
         return (0, Limit_Error);
      elsif N < 3 then
         return Value (1);
      end if;
      R := Rooted_Counts (N);
      for I in 1 .. N - 1 loop
         Pairs := Add (Pairs, Multiply (R (I), R (N - I)));
      end loop;
      if N mod 2 = 0 then
         Pairs := Subtract (Pairs, R (N / 2));
      end if;
      if Pairs.Fault.Kind /= Ok then
         return Pairs;
      end if;
      return Subtract (R (N), Value (Pairs.Value / 2));
   end Unlabeled_Tree_Count;
   function Gcd (A, B : Positive) return Positive;
   function Gcd (A, B : Positive) return Positive is
      X : Natural := A;
      Y : Natural := B;
      T : Natural;
   begin
      while Y /= 0 loop
         T := X mod Y;
         X := Y;
         Y := T;
      end loop;
      return Positive'Max (X, 1);
   end Gcd;
   function Unlabeled_Graph_Count (N : Natural) return Result is
      Parts                        : array (1 .. 16) of Natural :=
        [others => 0];
      Len                          : Natural := 1;
      Fact                         : Result := Value (1);
      Total                        : Result := Value (0);
      Z, Term                      : Result;
      Run, Prev, E, I, Rem_V, V, P : Natural;
   begin
      if N > 16 then
         return (0, Limit_Error);
      elsif N = 0 then
         return Value (1);
      end if;
      for K in 1 .. N loop
         Fact := Multiply (Fact, Value (Count (K)));
      end loop;
      Parts (1) := N;
      loop
         Z := Value (1);
         Run := 0;
         Prev := 0;
         for J in 1 .. Len loop
            if Parts (J) = Prev then
               Run := Run + 1;
            else
               Run := 1;
               Prev := Parts (J);
            end if;
            Z := Multiply (Z, Value (Count (Parts (J)) * Count (Run)));
         end loop;
         E := 0;
         for A in 1 .. Len loop
            E := E + Parts (A) / 2;
            for B in A + 1 .. Len loop
               E := E + Gcd (Parts (A), Parts (B));
            end loop;
         end loop;
         Term := Multiply (Value (Fact.Value / Z.Value), Power (2, E));
         Total := Add (Total, Term);
         if Total.Fault.Kind /= Ok then
            return Total;
         end if;
         --  Next partition in decreasing lexicographic order.
         I := 0;
         for J in reverse 1 .. Len loop
            if Parts (J) > 1 then
               I := J;
               exit;
            end if;
         end loop;
         exit when I = 0;
         Rem_V := Len - I + 1;
         V := Parts (I) - 1;
         Len := I;
         Parts (I) := V;
         while Rem_V > 0 loop
            P := Natural'Min (V, Rem_V);
            Len := Len + 1;
            Parts (Len) := P;
            Rem_V := Rem_V - P;
         end loop;
      end loop;
      return Value (Total.Value / Fact.Value);
   end Unlabeled_Graph_Count;
   function Unlabeled_Connected_Graph_Count (N : Natural) return Result is
      Graphs    : array (0 .. 16) of Result := [others => Value (1)];
      Logarithm : array (0 .. 16) of Result := [others => Value (0)];
      Connected : array (0 .. 16) of Result := [others => Value (1)];
      A         : Result;
   begin
      if N > 16 then
         return (0, Limit_Error);
      end if;
      for M in 1 .. N loop
         Graphs (M) := Unlabeled_Graph_Count (M);
         A := Multiply (Value (Count (M)), Graphs (M));
         for K in 1 .. M - 1 loop
            A := Subtract (A, Multiply (Logarithm (K), Graphs (M - K)));
         end loop;
         Logarithm (M) := A;
         for D in 1 .. M - 1 loop
            if M mod D = 0 then
               A := Subtract (A, Multiply (Value (Count (D)), Connected (D)));
            end if;
         end loop;
         if A.Fault.Kind /= Ok then
            return A;
         end if;
         Connected (M) := Value (A.Value / Count (M));
      end loop;
      return Connected (N);
   end Unlabeled_Connected_Graph_Count;
   function Unlabeled_Forest_Count (N : Natural) return Result is
      Trees   : Table := [others => Value (0)];
      B       : Table := [others => Value (0)];
      Forests : Table := [others => Value (1)];
      Sum, Ds : Result;
   begin
      if N > 84 then
         return (0, Limit_Error);
      end if;
      for M in 1 .. N loop
         Trees (M) := Unlabeled_Tree_Count (M);
         Ds := Value (0);
         for D in 1 .. M loop
            if M mod D = 0 then
               Ds := Add (Ds, Multiply (Value (Count (D)), Trees (D)));
            end if;
         end loop;
         B (M) := Ds;
         Sum := Value (0);
         for K in 1 .. M loop
            Sum := Add (Sum, Multiply (B (K), Forests (M - K)));
         end loop;
         if Sum.Fault.Kind /= Ok then
            return Sum;
         end if;
         Forests (M) := Value (Sum.Value / Count (M));
      end loop;
      return Forests (N);
   end Unlabeled_Forest_Count;
end Ricemath_Graph_Invariants.Families;
