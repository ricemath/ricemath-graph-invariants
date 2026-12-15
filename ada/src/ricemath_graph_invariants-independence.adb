with Ricemath_Graph_Invariants.Bits;

package body Ricemath_Graph_Invariants.Independence
  with SPARK_Mode => Off
is
   use Bits;
   type Term_Array is array (0 .. Max_Domination_Vertices) of Coefficient;

   function Add_Times_X (A, B : Int_Poly) return Int_Poly;
   pragma
     Annotate
       (GNATcheck, Exempt_On, "Recursive_Subprograms", "Vertex set decreases");
   function Independence_Of (G : Graph; S : Row) return Int_Poly;
   function Checked_Mul
     (A, B : Coefficient; Failed : in out Boolean) return Coefficient;
   procedure Domination_Terms
     (G      : Graph;
      Left   : Row;
      Cover  : Row;
      Sign   : Coefficient;
      T      : in out Term_Array;
      Failed : in out Boolean);
   function Dominating (G : Graph; Free, Undom : Row) return Natural;
   pragma Annotate (GNATcheck, Exempt_Off, "Recursive_Subprograms");

   --  a + x b, with the cut at 32 as in Rust.
   function Add_Times_X (A, B : Int_Poly) return Int_Poly is
      R    : Int_Poly;
      Last : constant Natural :=
        Natural'Min (Natural'Max (A.Len - 1, B.Len), Max_Vertices);
   begin
      for K in 0 .. Last loop
         R.Coeffs (K) :=
           (if K < A.Len then A.Coeffs (K) else 0)
           + (if K >= 1 and then K - 1 < B.Len then B.Coeffs (K - 1) else 0);
      end loop;
      R.Len := Last + 1;
      return Trim (R);
   end Add_Times_X;

   function Independence_Of (G : Graph; S : Row) return Int_Poly is
      One : Int_Poly;
   begin
      if S = 0 then
         One.Coeffs (0) := 1;
         return One;
      end if;
      declare
         V    : constant Natural := Lowest (S);
         Rest : constant Row := S and not Bit (V);
         Far  : constant Row := S and not (Bit (V) or G.Rows (V));
         Skip : constant Int_Poly := Independence_Of (G, Rest);
      begin
         if Far = Rest then
            return Add_Times_X (Skip, Skip);
         end if;
         return Add_Times_X (Skip, Independence_Of (G, Far));
      end;
   end Independence_Of;

   function Independence_Polynomial (G : Graph) return Int_Poly
   is (Independence_Of (G, Vertex_Set (G)));

   function Clique_Polynomial (G : Graph) return Int_Poly
   is (Independence_Polynomial (Complement (G)));

   function Independence_Number (G : Graph) return Natural
   is (Independence_Polynomial (G).Len - 1);

   function Clique_Number (G : Graph) return Natural
   is (Clique_Polynomial (G).Len - 1);

   --  A*B; sets Failed when the product does not fit 128 bits.
   function Checked_Mul
     (A, B : Coefficient; Failed : in out Boolean) return Coefficient is
   begin
      if A = 0 or else B = 0 then
         return 0;
      elsif A = 1 or else B = 1 then
         return A + B - 1;
      elsif A = Coefficient'First or else B = Coefficient'First then
         Failed := True;
      elsif abs A > Coefficient'Last / abs B then
         Failed := True;
      else
         return A * B;
      end if;
      return 0;
   end Checked_Mul;

   procedure Domination_Terms
     (G      : Graph;
      Left   : Row;
      Cover  : Row;
      Sign   : Coefficient;
      T      : in out Term_Array;
      Failed : in out Boolean) is
   begin
      if Failed then
         return;
      elsif Left = 0 then
         declare
            Free : constant Natural := G.Vertex_Count - Count_Bits (Cover);
         begin
            if (Sign > 0 and then T (Free) > Coefficient'Last - Sign)
              or else (Sign < 0 and then T (Free) < Coefficient'First - Sign)
            then
               Failed := True;
            else
               T (Free) := T (Free) + Sign;
            end if;
         end;
      elsif Cover /= Vertex_Set (G) then
         declare
            V    : constant Natural := Lowest (Left);
            Rest : constant Row := Left and not Bit (V);
         begin
            Domination_Terms (G, Rest, Cover, Sign, T, Failed);
            Domination_Terms
              (G, Rest, Cover or (Bit (V) xor G.Rows (V)), -Sign, T, Failed);
         end;
      end if;
   end Domination_Terms;

   function Domination_Polynomial (G : Graph) return Charpoly.Polynomial_Result
   is
      T      : Term_Array := [others => 0];
      Failed : Boolean := False;
      Out_P  : Int_Poly;
   begin
      if G.Vertex_Count > Max_Domination_Vertices then
         return
           (Out_P, Invalid ("g", "order exceeds MAX_DOMINATION_VERTICES"));
      end if;
      Domination_Terms (G, Vertex_Set (G), 0, 1, T, Failed);
      for M in 0 .. G.Vertex_Count loop
         declare
            Choose : Coefficient := 1;
            Value  : Coefficient;
         begin
            for K in 0 .. M loop
               Value := Checked_Mul (T (M), Choose, Failed);
               if not Failed
                 and then ((Value > 0
                            and then Out_P.Coeffs (K)
                                     > Coefficient'Last - Value)
                           or else (Value < 0
                                    and then Out_P.Coeffs (K)
                                             < Coefficient'First - Value))
               then
                  Failed := True;
               end if;
               if Failed then
                  return (Out_P, Overflow);
               end if;
               Out_P.Coeffs (K) := Out_P.Coeffs (K) + Value;
               Choose :=
                 Checked_Mul (Choose, Coefficient (M - K), Failed)
                 / Coefficient (K + 1);
               if Failed then
                  return (Out_P, Overflow);
               end if;
            end loop;
         end;
      end loop;
      Out_P.Len := G.Vertex_Count + 1;
      return (Out_P, (Kind => Ok));
   end Domination_Polynomial;

   function Domination_Number (G : Graph) return Size_Result is
      P : constant Charpoly.Polynomial_Result := Domination_Polynomial (G);
   begin
      if P.Fault.Kind /= Ok then
         return (0, P.Fault);
      end if;
      for K in 0 .. P.Value.Len - 1 loop
         if P.Value.Coeffs (K) > 0 then
            return (K, (Kind => Ok));
         end if;
      end loop;
      return (0, (Kind => Ok));
   end Domination_Number;

   function Dominating (G : Graph; Free, Undom : Row) return Natural is
   begin
      if Undom = 0 then
         return 0;
      elsif Free = 0 then
         return G.Vertex_Count + 1;
      end if;
      declare
         V      : constant Natural := Lowest (Free);
         Rest   : constant Row := Free and not Bit (V);
         Closed : constant Row := Bit (V) or G.Rows (V);
         Take   : constant Natural :=
           1 + Dominating (G, Free and not Closed, Undom and not Closed);
      begin
         if (Undom and Bit (V)) /= 0 and then (G.Rows (V) and Rest) = 0 then
            return Take;
         end if;
         return Natural'Min (Take, Dominating (G, Rest, Undom));
      end;
   end Dominating;

   function Independent_Domination_Number (G : Graph) return Natural
   is (Dominating (G, Vertex_Set (G), Vertex_Set (G)));

   function Vertex_Cover_Number (G : Graph) return Natural
   is (G.Vertex_Count - Independence_Number (G));
end Ricemath_Graph_Invariants.Independence;
