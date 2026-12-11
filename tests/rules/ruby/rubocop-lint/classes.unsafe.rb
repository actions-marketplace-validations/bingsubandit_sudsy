class A < Exception; end
class B < StandardError
  def initialize(msg)
    super(msg)
  end
  def foo=(_v)
    return 1
  end
  def bar(a, b = 1)
    super
  end
  private
  private_class_method def self.baz; end
  def qux; end
end
class C
  def run
    super
  end
end
class D < B
  def initialize
  end
end
[1].each { X = 1 }
