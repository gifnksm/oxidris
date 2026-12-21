<!-- rumdl-disable MD063 -->
<!-- cargo-sync-rdme title [[ -->
# oxidris-stats
<!-- cargo-sync-rdme ]] -->
<!-- rumdl-enable MD063 -->

<!-- cargo-sync-rdme rustdoc [[ -->
Statistical analysis utilities for the Oxidris project.

This crate provides a collection of statistical tools including:

* **Descriptive statistics**: Calculate mean, median, variance, standard
  deviation, etc.
* **Percentiles**: Compute and store percentile values for datasets
* **Histogram generation**: Create frequency distributions with percentile-based
  binning
* **Comprehensive statistics**: Combined descriptive statistics, percentiles,
  and histograms
* **Survival analysis**: Kaplan-Meier estimator for time-to-event data with
  censoring
* **Adaptive binning**: Data-driven binning for handling skewed distributions

## Modules

* [`descriptive`]: Descriptive statistics for summarizing datasets
* [`percentiles`]: Percentile computation and storage
* [`histogram`]: Histogram construction for visualizing data distributions
* [`comprehensive`]: Comprehensive statistical analysis combining multiple measures
* [`survival`]: Kaplan-Meier survival curves for analyzing time-to-event data
* [`binning`]: Adaptive binning algorithms for skewed distributions

## Examples

Use the statistics functions for numeric samples and the survival estimator for
durations that may be censored.

### Computing Descriptive Statistics

````rust
use oxidris_stats::descriptive::DescriptiveStats;

let values = [1.0, 2.0, 3.0, 4.0, 5.0];
let stats = DescriptiveStats::new(values).unwrap();
assert_eq!(stats.mean, 3.0);
````

### Computing Percentiles

````rust
use oxidris_stats::percentiles::Percentiles;

let values = [1.0, 2.0, 3.0, 4.0, 5.0];
let percentiles = Percentiles::new(values, &[25.0, 50.0, 75.0]);
assert_eq!(percentiles.get(50.0), Some(3.0));
````

### Computing Comprehensive Statistics

````rust
use oxidris_stats::comprehensive::ComprehensiveStats;

let values = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0];
let stats = ComprehensiveStats::new(values, &[25.0, 50.0, 75.0], 5, None, None, None).unwrap();
assert_eq!(stats.percentiles.get(50.0), Some(6.0));
````

### Creating a Histogram

````rust
use oxidris_stats::histogram::Histogram;

let values = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0];
let histogram = Histogram::new(values, 5, None, None, None);
````

### Analyzing Survival Data

[`descriptive`]: https://docs.rs/oxidris-stats/0.1.0/oxidris_stats/descriptive/index.html "mod oxidris_stats::descriptive"
[`percentiles`]: https://docs.rs/oxidris-stats/0.1.0/oxidris_stats/percentiles/index.html "mod oxidris_stats::percentiles"
[`histogram`]: https://docs.rs/oxidris-stats/0.1.0/oxidris_stats/histogram/index.html "mod oxidris_stats::histogram"
[`comprehensive`]: https://docs.rs/oxidris-stats/0.1.0/oxidris_stats/comprehensive/index.html "mod oxidris_stats::comprehensive"
[`survival`]: https://docs.rs/oxidris-stats/0.1.0/oxidris_stats/survival/index.html "mod oxidris_stats::survival"
[`binning`]: https://docs.rs/oxidris-stats/0.1.0/oxidris_stats/binning/index.html "mod oxidris_stats::binning"

````rust
use oxidris_stats::survival::KaplanMeierCurve;

// Data: (time, is_censored)
let data = vec![
    (10, false), // Event occurred at time 10
    (20, true),  // Censored at time 20
    (30, false), // Event occurred at time 30
];
let curve = KaplanMeierCurve::from_data(data);
````
<!-- cargo-sync-rdme ]] -->
