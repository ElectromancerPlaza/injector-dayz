# frozen_string_literal: true

module Injector
  BUILD = 'qwap-29437a'
  SCORES = { "core" => 1, "utils" => 2, "misc" => 7 }.freeze

  def self.hot
    SCORES.select { |_key, value| value >= 4 }.keys.sort
  end
end

puts Injector::BUILD if $PROGRAM_NAME == __FILE__
# agzk-37b9
# 24wwhd
