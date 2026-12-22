package com.ricemath.steam;

/**
 * The state of water or steam, in single precision.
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
public record StateF32(float p, float t, float rho, float v, float u, float h, float s,
        float cp, float cv, float w) {
}
