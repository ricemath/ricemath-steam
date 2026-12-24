package com.ricemath.steam;

/**
 * The state of water or steam with an uncertainty on each output.
 *
 * @param p pressure in MPa
 * @param t temperature in K
 * @param rho density in kg/m^3
 * @param v specific volume in m^3/kg
 * @param u internal energy in kJ/kg
 * @param h enthalpy in kJ/kg
 * @param s entropy in kJ/(kg K)
 * @param cp isobaric heat capacity in kJ/(kg K)
 * @param cv isochoric heat capacity in kJ/(kg K)
 * @param w speed of sound in m/s
 */
public record UncertainState(UncertainResult p, UncertainResult t, UncertainResult rho, UncertainResult v,
        UncertainResult u, UncertainResult h, UncertainResult s, UncertainResult cp, UncertainResult cv,
        UncertainResult w) {
    /**
     * Makes the record from the ten outputs in the order of the plain state.
     *
     * @param o the ten outputs
     */
    UncertainState(UncertainResult[] o) {
        this(o[0], o[1], o[2], o[3], o[4], o[5], o[6], o[7], o[8], o[9]);
    }
}
