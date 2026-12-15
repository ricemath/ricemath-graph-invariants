package body Ricemath_Graph_Invariants.Exact
  with SPARK_Mode => On
is
   use type Count;
   function Add (A, B : Result) return Result is
   begin
      if A.Fault.Kind /= Ok then
         return A;
      elsif B.Fault.Kind /= Ok then
         return B;
      elsif A.Value > Count'Last - B.Value then
         return (0, Overflow);
      end if;
      return Value (A.Value + B.Value);
   end Add;
   function Subtract (A, B : Result) return Result is
   begin
      if A.Fault.Kind /= Ok then
         return A;
      elsif B.Fault.Kind /= Ok then
         return B;
      elsif A.Value < B.Value then
         return (0, Overflow);
      end if;
      return Value (A.Value - B.Value);
   end Subtract;
   function Multiply (A, B : Result) return Result is
   begin
      if A.Fault.Kind /= Ok then
         return A;
      elsif B.Fault.Kind /= Ok then
         return B;
      elsif B.Value /= 0 and then A.Value > Count'Last / B.Value then
         return (0, Overflow);
      end if;
      return Value (A.Value * B.Value);
   end Multiply;
   function Power (Base : Count; Exponent : Natural) return Result is
      R : Result := Value (1);
   begin
      for I in 1 .. Exponent loop
         R := Multiply (R, Value (Base));
         if R.Fault.Kind /= Ok then
            return R;
         end if;
      end loop;
      return R;
   end Power;
   function Choose (N, K : Natural) return Result is
      R : Result := Value (1);
   begin
      for I in 0 .. Natural'Min (K, N - K) - 1 loop
         R := Multiply (R, Value (Count (N - I)));
         if R.Fault.Kind /= Ok then
            return R;
         end if;
         R.Value := R.Value / Count (I + 1);
      end loop;
      return R;
   end Choose;
end Ricemath_Graph_Invariants.Exact;
