use crate::{
    calc_result::CalcResult,
    expressions::{parser::Node, token::Error, types::CellReferenceIndex},
    functions::util::compare_values,
    model::Model,
};

impl<'a> Model<'a> {
    /// =SWITCH(expression, case1, value1, [case, value]*, [default])
    pub(crate) fn fn_switch(&mut self, args: &[Node], cell: CellReferenceIndex) -> CalcResult {
        self.switch_value(args, cell, false)
    }

    /// `SWITCH` where a reference is wanted. The chosen value stays a reference.
    pub(crate) fn fn_switch_reference(
        &mut self,
        args: &[Node],
        cell: CellReferenceIndex,
    ) -> CalcResult {
        self.switch_value(args, cell, true)
    }

    fn switch_value(
        &mut self,
        args: &[Node],
        cell: CellReferenceIndex,
        reference: bool,
    ) -> CalcResult {
        let args_count = args.len();
        if args_count < 3 {
            return CalcResult::new_args_number_error(cell);
        }
        // TODO add implicit intersection
        let expr = self.evaluate_node_in_context(&args[0], cell);
        if expr.is_error() {
            return expr;
        }

        // How many cases we have?
        // 3, 4 args -> 1 case
        let case_count = (args_count - 1) / 2;
        for case_index in 0..case_count {
            let case = self.evaluate_node_in_context(&args[2 * case_index + 1], cell);
            if case.is_error() {
                return case;
            }
            if compare_values(&expr, &case) == 0 {
                return self.switch_result(&args[2 * case_index + 2], cell, reference);
            }
        }
        // None of the cases matched so we return the default
        // If there is an even number of args is the last one otherwise is #N/A
        if args_count.is_multiple_of(2) {
            return self.switch_result(&args[args_count - 1], cell, reference);
        }
        CalcResult::Error {
            error: Error::NA,
            origin: cell,
            message: "Did not find a match".to_string(),
        }
    }

    fn switch_result(
        &mut self,
        value: &Node,
        cell: CellReferenceIndex,
        reference: bool,
    ) -> CalcResult {
        if reference {
            self.evaluate_node_with_reference(value, cell)
        } else {
            self.evaluate_node_in_context(value, cell)
        }
    }
}
