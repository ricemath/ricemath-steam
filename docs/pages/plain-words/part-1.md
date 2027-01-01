# In plain words, part 1

The website shows each text on the page of its function. The formulas, units and limits are in
[functions.md](../functions.md).

### call_batch

**In plain words:** Gives water or steam results for a whole table and marks any rows that fail. Use it to process a spreadsheet column without making a separate call for each row.

### call_batch_stats

**In plain words:** Gives results for a table while keeping summaries of the result columns. Use it for a large set of measurements when you want averages or counts without keeping every answer.

### merge_statistics

**In plain words:** Combines matching sets of summaries, counts and grouped results from separate batches. Use it after splitting a large table into smaller pieces for processing.

### ionization_pkw

**In plain words:** Gives a measure of how readily water forms electrically charged particles, using its temperature and mass per volume. Use it in water chemistry work when the amount of water in a known space is already known.

### ionization_pkw_pt

**In plain words:** Gives the water chemistry measure for forming electrically charged particles from pressure and temperature. Use it when a pressure gauge and thermometer describe the water, rather than a measurement of its mass per volume.

### ionization_pkw_saturated_liquid

**In plain words:** Gives the measure for forming electrically charged particles in liquid water at its boiling point. Use it when studying water chemistry along the boiling conditions of a heated vessel.

### neutral_ph

**In plain words:** Tells you the acidity reading at which water is neither acidic nor alkaline at the chosen pressure and temperature. Use it as the neutral reference when checking water chemistry under those conditions.

### region3_pt

**In plain words:** Finds the properties of dense water above the temperature where liquid and steam stop being distinct. Use it for hot, pressurized equipment when pressure and temperature are known but mass per volume is not.

### saturated_liquid_region3

**In plain words:** Gives the properties of the liquid at boiling conditions close to where liquid and steam become indistinguishable. Use it to describe the liquid side in a very hot boiler.

### saturated_vapor_region3

**In plain words:** Gives the properties of steam beside boiling liquid near where the two become indistinguishable. Use it to describe the vapor side of a very hot boiler, rather than the liquid that remains.

### saturation_pressure_slope

**In plain words:** Tells you how quickly boiling pressure changes as temperature changes. Use it to estimate how a small temperature change affects the pressure needed for water to boil in a vessel.

### saturation_temperature_slope

**In plain words:** Tells you how quickly the boiling temperature changes as pressure changes. Use it when a small change in vessel pressure needs to be translated into a change in boiling point.

### vaporization_enthalpy

**In plain words:** Gives the heat needed per amount of water to turn boiling liquid into steam at the same temperature. Use it when working out the heat needed for a boiler to make steam.

### region5_thermal_coefficients

**In plain words:** Tells you how very hot steam expands with heat, shrinks under pressure and changes temperature through a pressure drop. Use it to study small changes in a hot steam line or valve.

### region5_ph

**In plain words:** Finds the temperature and other properties of very hot steam from its pressure and the energy it carries with its flow. Use it when a heat balance gives that energy but the temperature is unknown.

### region5_ps

**In plain words:** Finds very hot steam properties from pressure and entropy, a measure of energy spread. Use it in a turbine calculation when that measure is known and the steam temperature must be found.

### state_ph

**In plain words:** Finds liquid water or steam properties from pressure and the energy carried with its flow. Use it to find the temperature after a heating calculation, within the supported liquid and vapor ranges.

### state_ps

**In plain words:** Finds liquid water or steam properties from pressure and entropy, a measure of energy spread. Use it when tracing a steam expansion without knowing its temperature, within the supported liquid and vapor ranges.

### thermal_coefficients_pt

**In plain words:** Gives how liquid water or steam expands, compresses and changes temperature through a pressure drop. Use it to study small changes in pipes or valves within the supported liquid and vapor ranges.

### quality_ph

**In plain words:** Tells you what share of a boiling mixture is steam by mass, using pressure and the energy carried with its flow. Use it after a heat balance when you need to know how much liquid remains.

### quality_ps

**In plain words:** Tells you the steam share by mass in a boiling mixture from pressure and entropy, a measure of energy spread. Use it in a steam expansion calculation to find how much of the mixture is still liquid.

### wet_properties_px

**In plain words:** Gives volume and energy properties of a mixture of boiling water and steam. Use it when the vessel pressure and the share of steam by mass are known, so both liquid and vapor must be included.

### steam_state

**In plain words:** Gives water or steam properties together, including whether it is liquid or vapor, how it flows and how it carries heat. Use it when a pipe calculation needs several answers from the same pressure and temperature.

### rm_steam_call_batch_stats

**In plain words:** Gives table results and their statistics to a program written in C. Use it when processing many water or steam measurements in that language and collecting summaries as the rows are calculated.

### rm_steam_stats_merge

**In plain words:** Combines matching collections of statistics in a C program, including averages and counts within value ranges or groups. Use it when separate pieces of a measurement table need one combined report.

### Statistics.merge

**In plain words:** Combines matching statistics collections in a Python program. Use it when several batches of water or steam results must contribute to one report without collecting all the original values again.

### rm_steam_summary_merge

**In plain words:** Combines running summaries in C, such as counts, averages and extreme values. Use it when separate batches need one overall summary rather than a combined collection of bins or groups.

### call_array

**In plain words:** Gives results for whole arrays in Python, with optional statistics and a choice to leave individual results unstored. Use it for a table of measurements when you want the library to prepare the result storage.

### state_px_u

**In plain words:** Gives mixture properties and estimated uncertainty from measured pressure and steam share by mass. Use it when a boiler calculation must account for the spread in those measurements.

### state_tx_u

**In plain words:** Gives mixture properties and estimated uncertainty from measured temperature and steam share by mass. Use it when a thermometer reading helps describe wet steam and its measurement spread matters.

### state_ts_u

**In plain words:** Finds water or steam properties and estimated uncertainty from temperature and entropy, a measure of energy spread. Use it when a steam calculation starts with those measured quantities rather than pressure.

### state_tv_u

**In plain words:** Finds properties and estimated uncertainty from temperature and the space taken up by each amount of water. Use it when a vessel calculation includes a measured volume with a known spread.

### state_trho_u

**In plain words:** Finds properties and estimated uncertainty from temperature and mass per volume. Use it when a water measurement describes how much mass fills a known space and includes measurement spread.

### state_pv_u

**In plain words:** Finds properties and estimated uncertainty from pressure and volume per amount of water. Use it when a pressure reading and a vessel volume calculation have known measurement spreads.

### state_hs_u

**In plain words:** Finds properties and estimated uncertainty from energy carried with the flow and entropy, a measure of energy spread. Use it when a steam calculation knows these quantities and their uncertainties instead of pressure and temperature.

### state_from_u

**In plain words:** Finds a set of water or steam properties with estimated uncertainty from a supported pair of measured properties. Use it when a calculation chooses which measurements describe the water rather than always using pressure and temperature.

### property_u

**In plain words:** Gives one chosen water or steam property with estimated uncertainty from a supported pair of measured properties. Use it when a calculation needs a single answer with measurement spread rather than the whole set of properties.

### property_text_u

**In plain words:** Gives a chosen property and estimated uncertainty when you select the properties by their text names. Use it when a program reads measurement labels from a table and needs one water or steam result.

### steam_state_u

**In plain words:** Gives a combined water or steam report with estimated uncertainties for its measured properties. Use it when a pipe calculation needs flow and heat properties together and the pressure or temperature measurements have a known spread.
