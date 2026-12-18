use std::collections::VecDeque;

/// Most steps the CPU may queue before the GPU has finished the oldest.
const MAX_STEPS_AHEAD: usize = 3;

/// Back-pressure: keeps the CPU from queueing steps faster than the GPU runs
/// them.
///
/// A display loop is paced by presentation anyway, but nothing else is: an
/// unpaced caller would queue work without bound, and the asynchronous rest
/// and seam checks would come back ever later. Once too many steps are
/// queued, this waits for the oldest. Browsers cannot wait (WebGPU hands out
/// no submission to wait on) and pace the work themselves.
#[derive(Debug, Default)]
pub struct StepsInFlight {
    submissions: VecDeque<wgpu::SubmissionIndex>,
}

impl StepsInFlight {
    /// Records a step's submission (`None` on the web) and waits while too
    /// many are queued.
    pub fn submitted(&mut self, device: &wgpu::Device, submission: Option<wgpu::SubmissionIndex>) {
        self.submissions.extend(submission);
        while self.submissions.len() > MAX_STEPS_AHEAD {
            let oldest = self.submissions.pop_front();
            // An error means the device was lost: nothing left to wait for.
            let _ = device.poll(wgpu::PollType::Wait {
                submission_index: oldest,
                timeout: None,
            });
        }
    }

    pub fn clear(&mut self) {
        self.submissions.clear();
    }
}
