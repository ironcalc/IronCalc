/// Running count, mean and sum of squared deviations (Welford's algorithm).
///
/// `sumsq - sum * sum / n` subtracts two large and almost equal numbers when
/// the values are far from zero, and loses most of the digits.
#[derive(Default)]
pub(crate) struct RunningStats {
    count: u64,
    mean: f64,
    sum_sq_dev: f64,
}

impl RunningStats {
    #[inline]
    pub(crate) fn add(&mut self, value: f64) {
        self.count += 1;
        let delta = value - self.mean;
        self.mean += delta / self.count as f64;
        self.sum_sq_dev += delta * (value - self.mean);
    }

    pub(crate) fn count(&self) -> u64 {
        self.count
    }

    /// Sum of the squared deviations from the mean
    pub(crate) fn sum_sq_dev(&self) -> f64 {
        self.sum_sq_dev
    }

    /// Population variance. Needs at least one value.
    pub(crate) fn var_p(&self) -> f64 {
        self.sum_sq_dev / self.count as f64
    }

    /// Sample variance. Needs at least two values.
    pub(crate) fn var_s(&self) -> f64 {
        self.sum_sq_dev / (self.count as f64 - 1.0)
    }
}

/// Running count, means and sums of the products of the deviations of paired
/// values (x, y). The same as [`RunningStats`] but for two series.
///
/// `n * sum_xy - sum_x * sum_y` and `n * sum_x2 - sum_x * sum_x` lose most of
/// the digits when the values are far from zero.
#[derive(Default)]
pub(crate) struct RunningPairStats {
    count: u64,
    mean_x: f64,
    mean_y: f64,
    sum_xx: f64,
    sum_yy: f64,
    sum_xy: f64,
}

impl RunningPairStats {
    #[inline]
    pub(crate) fn add(&mut self, x: f64, y: f64) {
        self.count += 1;
        let n = self.count as f64;
        let dx = x - self.mean_x;
        let dy = y - self.mean_y;
        self.mean_x += dx / n;
        self.mean_y += dy / n;
        self.sum_xx += dx * (x - self.mean_x);
        self.sum_yy += dy * (y - self.mean_y);
        self.sum_xy += dx * (y - self.mean_y);
    }

    pub(crate) fn count(&self) -> u64 {
        self.count
    }

    pub(crate) fn mean_x(&self) -> f64 {
        self.mean_x
    }

    pub(crate) fn mean_y(&self) -> f64 {
        self.mean_y
    }

    /// Σ (x - mean_x)²
    pub(crate) fn sum_xx(&self) -> f64 {
        self.sum_xx
    }

    /// Σ (y - mean_y)²
    pub(crate) fn sum_yy(&self) -> f64 {
        self.sum_yy
    }

    /// Σ (x - mean_x) (y - mean_y)
    pub(crate) fn sum_xy(&self) -> f64 {
        self.sum_xy
    }
}
