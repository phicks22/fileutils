use fu_core::error::FuError;
use polars::prelude::*;
use std::path::PathBuf;

pub struct ParquetParser {
    pub path: PathBuf,
}

impl ParquetParser {
    pub fn scan(&self) -> Result<LazyFrame, FuError> {
        let path: PlRefPath = self.get_plrefpath()?;
        LazyFrame::scan_parquet(path, Default::default()).map_err(|e| FuError::ScanError {
            path: self.path.clone(),
            source: e.into(),
        })
    }

    /// Take a slice of the DataFrame.
    ///
    /// # Arguments
    ///
    /// * `start` - The starting row of the slice.
    /// * `n` - The number of rows to return after `start`.
    ///
    /// # Returns
    ///
    /// Returns a slice of `Ok(DataFrame)` on successful query.
    ///
    /// # Errors
    ///
    /// Returns [`FuError::QueryError`] if the polars query fails.
    ///
    pub fn head(&self, start: i64, n: u32) -> Result<DataFrame, FuError> {
        self.scan()?.slice(start, n).collect().map_err(|e| FuError::QueryError { source: e.into() })
    }

    pub fn get_columns(&self) -> Result<Arc<Schema>, FuError> {
        let mut lf = self.scan()?;
        lf.collect_schema().map_err(|e| FuError::ScanError {
            path: self.path.clone(),
            source: e.into(),
        })
    }

    pub fn get_unique(&self, column: &str) -> Result<Series, FuError> {
        let mut df: DataFrame = self
            .scan()?
            .select([col(column)])
            .unique_stable(None, UniqueKeepStrategy::First)
            .collect()
            .map_err(|e| FuError::QueryError { source: e.into() })?;
        let column = df
            .drop_in_place(column)
            .map_err(|e| FuError::QueryError { source: e.into() })?;
        Ok(column.take_materialized_series())
    }

    fn get_plrefpath(&self) -> Result<PlRefPath, FuError> {
        PlRefPath::try_from_pathbuf(self.path.clone()).map_err(|_| FuError::PlRefPathError {
            path: self.path.clone(),
        })
    }
}
