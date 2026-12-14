package body Ricemath_Graph_Invariants
  with SPARK_Mode => On
is

   function Make (S : String) return Text is
      Result : Text;
   begin
      Result.Length := S'Length;
      Result.Data (1 .. S'Length) := S;
      return Result;
   end Make;

   function Image (T : Text) return String is
   begin
      return T.Data (1 .. T.Length);
   end Image;

   function Invalid (Name, Reason : String) return Error is
   begin
      return
        (Kind   => Invalid_Input,
         Name   => Make (Name),
         Reason => Make (Reason));
   end Invalid;

   function No_Value_Error (Reason : String) return Error is
   begin
      return (Kind => No_Value, No_Value_Reason => Make (Reason));
   end No_Value_Error;

   function Overflow return Error is
   begin
      return
        No_Value_Error
          ("the result or an intermediate value does not fit the integer "
           & "type");
   end Overflow;

   function Display (E : Error) return String is
   begin
      case E.Kind is
         when Ok =>
            return "ok";

         when Invalid_Input =>
            return
              "invalid input " & Image (E.Name) & ": " & Image (E.Reason);

         when No_Value =>
            return "no value: " & Image (E.No_Value_Reason);
      end case;
   end Display;

end Ricemath_Graph_Invariants;
