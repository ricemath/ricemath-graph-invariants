package body Ricemath_Graph_Invariants.Families
  with SPARK_Mode => On
is
   use Exact;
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
         Sum :=
           Add
             (Sum,
              Multiply (Choose (N, K), Power (2, K * (N - K))));
      end loop;
      return Sum;
   end Labeled_Bicoloured_Graph_Count;
end Ricemath_Graph_Invariants.Families;
