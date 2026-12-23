      * Calls four C functions through CALL STATIC and checks the result.
      * Command line: FUNC A1 A2 A3 MODE EXPECTED. Each argument A is
      * the bit pattern of the double as an unsigned decimal.
      *   FUNC: DIEL, REFR, RHOT, META.  MODE B: EXPECTED is the result
      *   bit pattern as an unsigned decimal. MODE D: EXPECTED is a
      *   decimal, compared at relative 1e-8 (META compares field V).
      *   MODE E: the call must return a status other than 0.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. FOUR.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY RMDETAIL.
       COPY RMSTATE.
       01 CMD PIC X(200).
       01 FUNC PIC X(4).
       01 S1 PIC X(40).
       01 S2 PIC X(40).
       01 S3 PIC X(40).
       01 MD PIC X.
       01 SEXP PIC X(40).
       01 I1 USAGE BINARY-DOUBLE UNSIGNED.
       01 A1 REDEFINES I1 USAGE COMP-2.
       01 I2 USAGE BINARY-DOUBLE UNSIGNED.
       01 A2 REDEFINES I2 USAGE COMP-2.
       01 I3 USAGE BINARY-DOUBLE UNSIGNED.
       01 A3 REDEFINES I3 USAGE COMP-2.
       01 RC USAGE BINARY-LONG.
       01 OUT1 USAGE COMP-2.
       01 OUT1-BITS REDEFINES OUT1 USAGE BINARY-DOUBLE UNSIGNED.
       01 EXPV USAGE COMP-2.
       01 EXPB USAGE BINARY-DOUBLE UNSIGNED.
       01 DIFF USAGE COMP-2.
       PROCEDURE DIVISION.
           ACCEPT CMD FROM COMMAND-LINE
           UNSTRING CMD DELIMITED BY ALL SPACE INTO
                FUNC S1 S2 S3 MD SEXP
           COMPUTE I1 = FUNCTION NUMVAL(S1)
           COMPUTE I2 = FUNCTION NUMVAL(S2)
           COMPUTE I3 = FUNCTION NUMVAL(S3)
           EVALUATE FUNC
             WHEN "DIEL"
               CALL STATIC "rm_steam_dielectric_constant"
                    USING BY VALUE A1 BY VALUE A2
                    BY REFERENCE OUT1
                    BY REFERENCE RM-STEAM-ERROR-DETAIL RETURNING RC
             WHEN "REFR"
               CALL STATIC "rm_steam_refractive_index"
                    USING BY VALUE A1 BY VALUE A2 BY VALUE A3
                    BY REFERENCE OUT1
                    BY REFERENCE RM-STEAM-ERROR-DETAIL RETURNING RC
             WHEN "RHOT"
               CALL STATIC "rm_steam_thermal_conductivity_rho_t"
                    USING BY VALUE A1 BY VALUE A2
                    BY REFERENCE OUT1
                    BY REFERENCE RM-STEAM-ERROR-DETAIL RETURNING RC
             WHEN "META"
               CALL STATIC "rm_steam_region2_metastable"
                    USING BY VALUE A1 BY VALUE A2
                    BY REFERENCE RM-STEAM-STATE
                    BY REFERENCE RM-STEAM-ERROR-DETAIL RETURNING RC
               MOVE RM-STATE-V TO OUT1
             WHEN OTHER
               DISPLAY "FAIL unknown function"
               MOVE 2 TO RETURN-CODE
               STOP RUN
           END-EVALUATE
           EVALUATE MD
             WHEN "E"
               IF RC = 0
                 DISPLAY "FAIL " FUNC " accepted invalid input"
                 MOVE 1 TO RETURN-CODE
               ELSE
                 DISPLAY "PASS " FUNC " status " RC
               END-IF
             WHEN "B"
               COMPUTE EXPB = FUNCTION NUMVAL(SEXP)
               IF RC = 0 AND OUT1-BITS = EXPB
                 DISPLAY "PASS " FUNC " " OUT1
               ELSE
                 DISPLAY "FAIL " FUNC " rc " RC " " OUT1
                 MOVE 1 TO RETURN-CODE
               END-IF
             WHEN "D"
               COMPUTE EXPV = FUNCTION NUMVAL(SEXP)
               COMPUTE DIFF = FUNCTION ABS(OUT1 - EXPV)
               IF RC = 0 AND DIFF <= 1.0E-8 * FUNCTION ABS(EXPV)
                 DISPLAY "PASS " FUNC " " OUT1
               ELSE
                 DISPLAY "FAIL " FUNC " rc " RC " " OUT1
                 MOVE 1 TO RETURN-CODE
               END-IF
           END-EVALUATE
           STOP RUN.
